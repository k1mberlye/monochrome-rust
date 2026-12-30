use std::sync::Arc;
use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use crate::gateway::AppState;

#[derive(Serialize)]
pub struct HealthResponse {
    status: &'static str,
    service: &'static str,
    version: &'static str,
    upstream_count: usize,
}

pub async fn healthz(State(state): State<Arc<AppState>>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok", service: "monochrome-rust", version: env!("CARGO_PKG_VERSION"),
        upstream_count: state.config.upstream_origins.len(),
    })
}

pub async fn readyz(State(state): State<Arc<AppState>>) -> (StatusCode, Json<HealthResponse>) {
    let ready = !state.config.upstream_origins.is_empty();
    let status = if ready { StatusCode::OK } else { StatusCode::SERVICE_UNAVAILABLE };
    (status, Json(HealthResponse {
        status: if ready { "ready" } else { "not_ready" }, service: "monochrome-rust",
        version: env!("CARGO_PKG_VERSION"), upstream_count: state.config.upstream_origins.len(),
    }))
}
