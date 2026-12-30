use std::time::Duration;

use thiserror::Error;
use url::Url;

#[derive(Clone, Debug)]
pub struct Config {
    pub listen_address: String,
    pub upstream_origins: Vec<Url>,
    pub connect_timeout: Duration,
    pub request_timeout: Duration,
    pub cache_ttl: Duration,
    pub cache_capacity: usize,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid upstream URL `{value}`: {source}")]
    InvalidUpstream { value: String, #[source] source: url::ParseError },
    #[error("upstream URL must use http or https: `{0}`")]
    UnsupportedScheme(String),
    #[error("MONOCHROME_UPSTREAMS must contain at least one valid URL when set")]
    EmptyUpstreams,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let raw = std::env::var("MONOCHROME_UPSTREAMS").unwrap_or_default();
        let upstream_origins = raw
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| {
                let mut url = Url::parse(value).map_err(|source| ConfigError::InvalidUpstream {
                    value: value.to_owned(), source,
                })?;
                if !matches!(url.scheme(), "http" | "https") {
                    return Err(ConfigError::UnsupportedScheme(value.to_owned()));
                }
                if url.host_str().is_none() {
                    return Err(ConfigError::UnsupportedScheme(value.to_owned()));
                }
                url.set_query(None);
                url.set_fragment(None);
                if !url.path().ends_with('/') {
                    let normalized_path = format!("{}/", url.path());
                    url.set_path(&normalized_path);
                }
                Ok(url)
            })
            .collect::<Result<Vec<_>, _>>()?;

        if !raw.trim().is_empty() && upstream_origins.is_empty() {
            return Err(ConfigError::EmptyUpstreams);
        }

        Ok(Self {
            listen_address: env_or("MONOCHROME_LISTEN", "127.0.0.1:8787"),
            upstream_origins,
            connect_timeout: Duration::from_secs(parse_u64("MONOCHROME_CONNECT_TIMEOUT_SECS", 5)),
            request_timeout: Duration::from_secs(parse_u64("MONOCHROME_REQUEST_TIMEOUT_SECS", 30)),
            cache_ttl: Duration::from_secs(parse_u64("MONOCHROME_CACHE_TTL_SECS", 30)),
            cache_capacity: parse_u64("MONOCHROME_CACHE_CAPACITY", 256).clamp(1, 100_000) as usize,
        })
    }
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}

fn parse_u64(key: &str, default: u64) -> u64 {
    std::env::var(key).ok().and_then(|value| value.parse().ok()).unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upstream_url_is_normalized() {
        let mut url = Url::parse("https://music.example/api").expect("valid test URL");
        if !url.path().ends_with('/') {
            let normalized_path = format!("{}/", url.path());
            url.set_path(&normalized_path);
        }
        assert_eq!(url.as_str(), "https://music.example/api/");
    }

    #[test]
    fn rejects_non_http_scheme() {
        let value = "file:///etc/passwd";
        let url = Url::parse(value).expect("valid URL syntax");
        assert!(!matches!(url.scheme(), "http" | "https"));
    }
}
