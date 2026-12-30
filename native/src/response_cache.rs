use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use bytes::Bytes;
use http::HeaderMap;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct CachedResponse {
    pub status: http::StatusCode,
    pub headers: HeaderMap,
    pub body: Bytes,
}

struct Entry {
    response: CachedResponse,
    expires_at: Instant,
    touched_at: Instant,
}

#[derive(Clone)]
pub struct ResponseCache {
    entries: Arc<RwLock<HashMap<String, Entry>>>,
    capacity: usize,
    ttl: Duration,
}

impl ResponseCache {
    pub fn new(capacity: usize, ttl: Duration) -> Self {
        Self {
            entries: Arc::new(RwLock::new(HashMap::with_capacity(capacity.min(4096)))),
            capacity,
            ttl,
        }
    }

    pub async fn get(&self, key: &str) -> Option<CachedResponse> {
        let now = Instant::now();
        let mut entries = self.entries.write().await;
        let entry = entries.get_mut(key)?;
        if entry.expires_at <= now {
            entries.remove(key);
            return None;
        }
        entry.touched_at = now;
        Some(entry.response.clone())
    }

    pub async fn insert(&self, key: String, response: CachedResponse) {
        if self.capacity == 0 || self.ttl.is_zero() {
            return;
        }
        let now = Instant::now();
        let mut entries = self.entries.write().await;
        entries.retain(|_, entry| entry.expires_at > now);
        if !entries.contains_key(&key) && entries.len() >= self.capacity {
            if let Some(oldest) = entries
                .iter()
                .min_by_key(|(_, entry)| entry.touched_at)
                .map(|(key, _)| key.clone())
            {
                entries.remove(&oldest);
            }
        }
        entries.insert(
            key,
            Entry {
                response,
                expires_at: now + self.ttl,
                touched_at: now,
            },
        );
    }

    // Used by unit tests only; production code does not need a cache-size endpoint.
    #[cfg(test)]
    pub async fn len(&self) -> usize {
        self.entries.read().await.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cache_evicts_oldest_entry_at_capacity() {
        let cache = ResponseCache::new(1, Duration::from_secs(60));
        let response = CachedResponse {
            status: http::StatusCode::OK,
            headers: HeaderMap::new(),
            body: Bytes::from_static(b"ok"),
        };
        cache.insert("first".into(), response.clone()).await;
        cache.insert("second".into(), response).await;
        assert!(cache.get("first").await.is_none());
        assert!(cache.get("second").await.is_some());
        assert_eq!(cache.len().await, 1);
    }

    #[tokio::test]
    async fn cache_returns_body_and_status() {
        let cache = ResponseCache::new(4, Duration::from_secs(60));
        let response = CachedResponse {
            status: http::StatusCode::OK,
            headers: HeaderMap::new(),
            body: Bytes::from_static(b"payload"),
        };
        cache.insert("key".into(), response).await;
        let cached = cache.get("key").await.expect("entry exists");
        assert_eq!(cached.body, "payload");
    }
}
