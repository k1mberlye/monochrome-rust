//! Native client for Monochrome's public catalog endpoints.
//!
//! This deliberately handles catalog metadata only. Protected audio stream
//! sessions are not synthesized or bypassed here.

use reqwest::blocking::Client;
use serde_json::Value;
use std::time::Duration;

const CATALOG_BASE: &str = "https://apiv2.monochrome.st/catalog";
const LEGACY_BASE: &str = "https://apiv2.monochrome.st/default";

#[derive(Clone, Debug)]
pub struct TrackSummary {
    pub id: String,
    pub title: String,
    pub artists: String,
    pub album: String,
    pub duration_seconds: u64,
    pub artwork: Option<String>,
}

#[derive(Debug)]
pub enum CatalogError {
    EmptyQuery,
    Network(String),
    Http(u16),
    InvalidResponse(String),
}

impl std::fmt::Display for CatalogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyQuery => write!(f, "Enter a search term."),
            Self::Network(message) => write!(f, "Catalog connection failed: {message}"),
            Self::Http(status) => write!(f, "Catalog returned HTTP {status}."),
            Self::InvalidResponse(message) => write!(f, "Invalid catalog response: {message}"),
        }
    }
}

pub struct CatalogClient {
    http: Client,
}

impl CatalogClient {
    pub fn new() -> Result<Self, CatalogError> {
        let http = Client::builder()
            .user_agent(concat!("Monochrome-Rust/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(20))
            .pool_idle_timeout(Duration::from_secs(90))
            .build()
            .map_err(|e| CatalogError::Network(e.to_string()))?;
        Ok(Self { http })
    }

    /// Mirrors the original TracksStreamerAPI search route and its legacy fallback.
    pub fn search(&self, query: &str) -> Result<Vec<TrackSummary>, CatalogError> {
        let query = query.trim();
        if query.is_empty() {
            return Err(CatalogError::EmptyQuery);
        }

        let primary = self.http
            .get(format!("{CATALOG_BASE}/search"))
            .query(&[("q", query)])
            .send();

        // The original JS client falls back when the catalog request fails at
        // the transport layer or returns a non-success status other than 400.
        let response = match primary {
            Ok(response) if response.status().is_success() || response.status().as_u16() == 400 => response,
            Ok(_) | Err(_) => self.http
                .get(format!("{LEGACY_BASE}/search"))
                .query(&[("q", query)])
                .send()
                .map_err(|e| CatalogError::Network(e.to_string()))?,
        };

        if !response.status().is_success() {
            return Err(CatalogError::Http(response.status().as_u16()));
        }

        let body: Value = response
            .json()
            .map_err(|e| CatalogError::InvalidResponse(e.to_string()))?;
        let tracks = body.get("tracks").and_then(Value::as_array).cloned().unwrap_or_default();

        Ok(tracks.into_iter().filter_map(parse_track).take(30).collect())
    }
}

fn first_string<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|key| value.get(*key).and_then(Value::as_str).filter(|s| !s.trim().is_empty()))
}

fn parse_track(value: Value) -> Option<TrackSummary> {
    let id = first_string(&value, &["trackId", "id"])?.to_owned();
    let title = first_string(&value, &["title"]).unwrap_or("Unknown title").to_owned();
    let artists = value.get("artistNames").and_then(Value::as_array)
        .map(|items| items.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))
        .filter(|s| !s.is_empty())
        .or_else(|| value.get("artists").and_then(Value::as_array)
            .map(|items| items.iter().filter_map(|a| first_string(a, &["name", "displayName"])).collect::<Vec<_>>().join(", ")))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown artist".to_owned());
    let album = first_string(&value, &["albumTitle", "releaseTitle"])
        .or_else(|| value.get("release").and_then(|v| first_string(v, &["title"])))
        .unwrap_or("").to_owned();
    let raw_duration = value.get("duration").and_then(Value::as_u64).unwrap_or(0);
    let duration_seconds = if raw_duration > 1000 { raw_duration / 1000 } else { raw_duration };
    let artwork = first_string(&value, &["artwork", "cover"]).map(str::to_owned);

    Some(TrackSummary { id, title, artists, album, duration_seconds, artwork })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_track_shape_used_by_catalog_api() {
        let track = parse_track(json!({
            "trackId": "123", "title": "Song", "artistNames": ["Artist"],
            "albumTitle": "Record", "duration": 215000, "artwork": "https://example.test/cover.jpg"
        })).expect("valid track");
        assert_eq!(track.id, "123");
        assert_eq!(track.artists, "Artist");
        assert_eq!(track.duration_seconds, 215);
    }

    #[test]
    fn accepts_artist_object_fallback() {
        let track = parse_track(json!({
            "id": "456", "title": "Song", "artists": [{"name": "Artist"}], "duration": 180
        })).expect("valid track");
        assert_eq!(track.artists, "Artist");
        assert_eq!(track.duration_seconds, 180);
    }

    #[test]
    fn ignores_entries_without_ids() {
        assert!(parse_track(json!({"title": "No ID"})).is_none());
    }
}
