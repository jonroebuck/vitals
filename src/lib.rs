use std::sync::Arc;
use std::time::Instant;

use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;

/// Shared state describing a running service.
pub struct HealthState {
    pub service_name: &'static str,
    pub version: &'static str,
    pub start_time: Instant,
}

impl HealthState {
    pub fn new(service_name: &'static str, version: &'static str) -> Self {
        Self {
            service_name,
            version,
            start_time: Instant::now(),
        }
    }
}

/// JSON response returned by `GET /health`.
///
/// The `checks` field is intentionally left as `Option<serde_json::Value>` so
/// callers can extend it with arbitrary dependency checks without breaking
/// existing consumers of the existing fields.
#[derive(Serialize)]
pub struct HealthResponse {
    pub service: &'static str,
    pub version: &'static str,
    pub status: &'static str,
    pub uptime_seconds: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checks: Option<serde_json::Value>,
}

/// Returns an Axum [`Router`] with `GET /health` wired to the given state.
///
/// Merge this into your service's existing router:
///
/// ```rust,no_run
/// use std::sync::Arc;
/// use vitals::{HealthState, health_router};
///
/// let state = Arc::new(HealthState::new("my-service", env!("CARGO_PKG_VERSION")));
/// let app = health_router(state);
/// ```
pub fn health_router(state: Arc<HealthState>) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .with_state(state)
}

async fn health_handler(State(state): State<Arc<HealthState>>) -> Json<HealthResponse> {
    Json(HealthResponse {
        service: state.service_name,
        version: state.version,
        status: "ok",
        uptime_seconds: state.start_time.elapsed().as_secs(),
        checks: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum_test::TestServer;

    fn make_server() -> TestServer {
        let state = Arc::new(HealthState::new("test-service", "1.2.3"));
        let app = health_router(state);
        TestServer::new(app).unwrap()
    }

    #[tokio::test]
    async fn health_returns_200() {
        let server = make_server();
        let response = server.get("/health").await;
        response.assert_status_ok();
    }

    #[tokio::test]
    async fn health_response_fields() {
        let server = make_server();
        let response = server.get("/health").await;
        let body: serde_json::Value = response.json();

        assert_eq!(body["service"], "test-service");
        assert_eq!(body["version"], "1.2.3");
        assert_eq!(body["status"], "ok");
        assert!(body["uptime_seconds"].is_number());
    }

    #[tokio::test]
    async fn checks_field_absent_by_default() {
        let server = make_server();
        let response = server.get("/health").await;
        let body: serde_json::Value = response.json();
        assert!(body.get("checks").is_none());
    }
}
