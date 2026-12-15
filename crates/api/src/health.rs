//! Liveness, readiness, metrics, and request-ID correlation middleware.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use axum::Json;
use axum::body::Body;
use axum::http::{HeaderName, HeaderValue, Request, Response};
use axum::middleware::Next;
use serde::Serialize;

static REQUESTS_TOTAL: AtomicU64 = AtomicU64::new(0);
static ERRORS_TOTAL: AtomicU64 = AtomicU64::new(0);
static START_TIME: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// JSON payload returned by `GET /health` and `GET /ready`.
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

/// `GET /ready` readiness handler.
pub async fn ready() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "money-flow",
    })
}

/// `GET /metrics` Prometheus-compatible text metrics handler.
pub async fn metrics() -> String {
    let start = START_TIME.get_or_init(Instant::now);
    let uptime = start.elapsed().as_secs();
    let reqs = REQUESTS_TOTAL.load(Ordering::Relaxed);
    let errs = ERRORS_TOTAL.load(Ordering::Relaxed);
    format!(
        "# TYPE http_requests_total counter\nhttp_requests_total {reqs}\n\
         # TYPE http_errors_total counter\nhttp_errors_total {errs}\n\
         # TYPE process_uptime_seconds gauge\nprocess_uptime_seconds {uptime}\n"
    )
}

/// Validates an incoming `x-request-id` (ASCII alphanumeric/dash/underscore, 1..=64 chars).
fn is_valid_request_id(val: &str) -> bool {
    !val.is_empty()
        && val.len() <= 64
        && val
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Axum middleware that validates or generates `x-request-id`, records metrics, and echoes the header.
pub async fn request_id_middleware(req: Request<Body>, next: Next) -> Response<Body> {
    let _ = START_TIME.get_or_init(Instant::now);
    REQUESTS_TOTAL.fetch_add(1, Ordering::Relaxed);

    let header_name = HeaderName::from_static("x-request-id");
    let req_id = req
        .headers()
        .get(&header_name)
        .and_then(|v| v.to_str().ok())
        .filter(|s| is_valid_request_id(s))
        .map(str::to_owned)
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    let span = tracing::info_span!(
        "http_request",
        request_id = %req_id,
        method = %req.method(),
        path = %req.uri().path()
    );
    let _entered = span.enter();

    let mut res = next.run(req).await;
    if res.status().is_server_error() || res.status().is_client_error() {
        ERRORS_TOTAL.fetch_add(1, Ordering::Relaxed);
    }
    if let Ok(val) = HeaderValue::from_str(&req_id) {
        res.headers_mut().insert(header_name, val);
    }
    res
}
