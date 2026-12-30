mod config;
mod gateway;
mod health;
mod response_cache;

use std::{net::SocketAddr, sync::Arc};

use axum::{Router, routing::get};
use config::Config;
use gateway::{AppState, proxy};
use health::{healthz, readyz};
use response_cache::ResponseCache;
use tokio::net::TcpListener;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .compact()
        .init();

    let config = Config::from_env()?;
    if config.upstream_origins.is_empty() {
        warn!("No upstream origins configured; /healthz works, API requests return 503");
    }

    let client = reqwest::Client::builder()
        .connect_timeout(config.connect_timeout)
        .timeout(config.request_timeout)
        .pool_idle_timeout(std::time::Duration::from_secs(90))
        .pool_max_idle_per_host(8)
        .tcp_keepalive(std::time::Duration::from_secs(30))
        .user_agent(concat!("Monochrome-Rust/", env!("CARGO_PKG_VERSION")))
        .build()?;

    let state = Arc::new(AppState {
        client,
        config: Arc::new(config.clone()),
        cache: ResponseCache::new(config.cache_capacity, config.cache_ttl),
        next_upstream: std::sync::atomic::AtomicUsize::new(0),
    });

    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/api/{*path}", get(proxy))
        .with_state(state);

    let address: SocketAddr = config.listen_address.parse()?;
    let listener = TcpListener::bind(address).await?;
    info!(%address, upstreams = config.upstream_origins.len(), "Monochrome Rust gateway listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            warn!(%error, "failed to install Ctrl-C handler");
        }
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => { signal.recv().await; }
            Err(error) => warn!(%error, "failed to install SIGTERM handler"),
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = terminate => {} }
}
