use std::sync::Arc;
use std::time::Instant;

use axum::{extract::State, routing::get, Json, Router};
use serde::Serialize;

/// Holds static metadata and the start time for a service.
pub struct HealthState {
    pub service_name: &'static str,
    pub version: &'static str,
    pub start_time: Instant,
}

#[derive(Serialize)]
struct HealthResponse {
    service: &'static str,
    version: &'static str,
    status: &'static str,
    uptime_seconds: u64,
}

async fn health_handler(State(state): State<Arc<HealthState>>) -> Json<HealthResponse> {
    Json(HealthResponse {
        service: state.service_name,
        version: state.version,
        status: "ok",
        uptime_seconds: state.start_time.elapsed().as_secs(),
    })
}

/// Returns a [`Router`] with `GET /health` wired up.
pub fn health_router(state: Arc<HealthState>) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .with_state(state)
}
