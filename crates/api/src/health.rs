//! Liveness health endpoint.

use axum::Json;
use serde::Serialize;

/// JSON payload returned by `GET /health`.
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    /// Service status (`ok`).
    pub status: &'static str,
    /// Service name.
    pub service: &'static str,
}

/// `GET /health` liveness handler.
pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "money-flow",
    })
}
