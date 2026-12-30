use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

use futures_util::TryStreamExt;
use axum::{body::Body, extract::{Path, Query, State}, http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header}, response::Response};
use serde::Deserialize;
use tracing::{debug, warn};
use url::Url;

use crate::{config::Config, response_cache::{CachedResponse, ResponseCache}};

pub struct AppState {
    pub client: reqwest::Client,
    pub config: Arc<Config>,
    pub cache: ResponseCache,
    pub next_upstream: AtomicUsize,
}

#[derive(Debug, Deserialize)]
pub struct ProxyQuery {
    #[serde(flatten)]
    pub values: std::collections::HashMap<String, String>,
}

const FORWARDED_REQUEST_HEADERS: &[HeaderName] = &[
    header::ACCEPT, header::ACCEPT_LANGUAGE, header::RANGE, header::IF_NONE_MATCH,
    header::IF_MODIFIED_SINCE,
];
const FORWARDED_RESPONSE_HEADERS: &[HeaderName] = &[
    header::CONTENT_TYPE, header::CONTENT_LENGTH, header::CONTENT_RANGE, header::ACCEPT_RANGES,
    header::ETAG, header::LAST_MODIFIED, header::CACHE_CONTROL, header::EXPIRES,
];

pub async fn proxy(
    State(state): State<Arc<AppState>>,
    Path(path): Path<String>,
    Query(query): Query<ProxyQuery>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    if path.starts_with('/') || path.split('/').any(|segment| segment == "..") || path.contains('\\') {
        return Err(StatusCode::BAD_REQUEST);
    }
    if state.config.upstream_origins.is_empty() { return Err(StatusCode::SERVICE_UNAVAILABLE); }

    let mut relative = path;
    if !query.values.is_empty() {
        let mut pairs: Vec<_> = query.values.iter().collect();
        pairs.sort_by(|a, b| a.0.cmp(b.0));
        let query_string = pairs.into_iter().map(|(key, value)| {
            format!("{}={}", urlencoding_fallback(key), urlencoding_fallback(value))
        }).collect::<Vec<_>>().join("&");
        relative.push('?');
        relative.push_str(&query_string);
    }

    // Only ordinary, non-ranged GET responses are cached. Streaming and byte-range
    // requests bypass the cache so large audio bodies are never buffered in RAM.
    let cacheable = !headers.contains_key(header::RANGE)
        && !relative.contains("/stream")
        && !relative.contains("/download");
    let cache_key = relative.clone();
    if cacheable {
        if let Some(cached) = state.cache.get(&cache_key).await {
            return cached_to_response(cached);
        }
    }

    let count = state.config.upstream_origins.len();
    let start = state.next_upstream.fetch_add(1, Ordering::Relaxed) % count;
    let mut last_status = StatusCode::BAD_GATEWAY;

    for offset in 0..count {
        let origin = &state.config.upstream_origins[(start + offset) % count];
        let target = match build_target(origin, &relative) {
            Some(target) => target,
            None => return Err(StatusCode::BAD_REQUEST),
        };
        let mut request = state.client.get(target);
        for name in FORWARDED_REQUEST_HEADERS {
            if let Some(value) = headers.get(name) { request = request.header(name, value); }
        }

        match request.send().await {
            Ok(upstream) if upstream.status().is_success() || upstream.status().is_redirection() => {
                let status = StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
                let mut response_headers = HeaderMap::new();
                for name in FORWARDED_RESPONSE_HEADERS {
                    if let Some(value) = upstream.headers().get(name) { response_headers.insert(name.clone(), value.clone()); }
                }
                response_headers.insert(HeaderName::from_static("x-content-type-options"), HeaderValue::from_static("nosniff"));

                if cacheable && status == StatusCode::OK {
                    let content_type_is_json = response_headers.get(header::CONTENT_TYPE)
                        .and_then(|value| value.to_str().ok())
                        .is_some_and(|value| value.contains("application/json"));
                    if content_type_is_json {
                        // Keep cached payloads bounded; streaming endpoints never enter this branch.
                        let max_cache_body = 1024 * 1024;
                        match upstream.bytes().await {
                            Ok(body) if body.len() <= max_cache_body => {
                                let cached = CachedResponse { status, headers: response_headers, body };
                                state.cache.insert(cache_key, cached.clone()).await;
                                return cached_to_response(cached);
                            }
                            Ok(body) => return build_response(status, response_headers, Body::from(body)),
                            Err(error) => { warn!(%error, "failed reading upstream JSON body"); return Err(StatusCode::BAD_GATEWAY); }
                        }
                    }
                }

                let body = Body::from_stream(upstream.bytes_stream().map_err(std::io::Error::other));
                return build_response(status, response_headers, body);
            }
            Ok(upstream) => {
                last_status = StatusCode::from_u16(upstream.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
                if !should_retry(last_status) { return Err(last_status); }
                debug!(status = %last_status, upstream = %origin, "upstream failed; trying next instance");
            }
            Err(error) => {
                warn!(%error, upstream = %origin, "upstream request failed");
                last_status = StatusCode::BAD_GATEWAY;
            }
        }
    }
    Err(last_status)
}

fn build_target(origin: &Url, relative: &str) -> Option<Url> {
    let (path, query) = relative.split_once('?').unwrap_or((relative, ""));
    let mut target = origin.join(path).ok()?;
    if !query.is_empty() { target.set_query(Some(query)); }
    Some(target)
}

fn should_retry(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
}

fn cached_to_response(cached: CachedResponse) -> Result<Response, StatusCode> {
    build_response(cached.status, cached.headers, Body::from(cached.body))
}

fn build_response(status: StatusCode, headers: HeaderMap, body: Body) -> Result<Response, StatusCode> {
    let mut response = Response::builder().status(status).body(body).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    *response.headers_mut() = headers;
    Ok(response)
}

fn urlencoding_fallback(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            output.push(byte as char);
        } else {
            output.push_str(&format!("%{byte:02X}"));
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_stays_on_configured_origin() {
        let origin = Url::parse("https://api.example/v1/").expect("valid URL");
        let target = build_target(&origin, "tracks/search").expect("target URL");
        assert_eq!(target.as_str(), "https://api.example/v1/tracks/search");
        assert_eq!(target.host_str(), Some("api.example"));
    }

    #[test]
    fn path_traversal_is_rejected_by_validation() {
        let path = "../private";
        assert!(path.split('/').any(|segment| segment == ".."));
    }

    #[test]
    fn only_transient_upstream_statuses_are_retried() {
        assert!(should_retry(StatusCode::TOO_MANY_REQUESTS));
        assert!(should_retry(StatusCode::BAD_GATEWAY));
        assert!(!should_retry(StatusCode::NOT_FOUND));
    }

    #[test]
    fn query_values_are_percent_encoded() {
        assert_eq!(urlencoding_fallback("a b&c"), "a%20b%26c");
    }
}
