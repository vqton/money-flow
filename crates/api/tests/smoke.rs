use api::{ApiError, router};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use domain::AccountingError;
use http_body_util::BodyExt;
use tower::ServiceExt;

#[tokio::test]
async fn health_returns_200_ok() {
    let resp = router()
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");

    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.expect("body").to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(json["status"], "ok");
    assert_eq!(json["service"], "money-flow");
}

#[test]
fn period_closed_maps_to_422() {
    let err = ApiError::from(AccountingError::PeriodClosed("2027-07".to_owned()));
    assert_eq!(err.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(err.code, "PERIOD_CLOSED");
}

#[test]
fn internal_error_maps_to_500_without_leaking_details() {
    let err = ApiError::internal();
    assert_eq!(err.status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(err.code, "INTERNAL_ERROR");
    assert_eq!(err.message, "internal server error");
}

#[tokio::test]
async fn observability_ready_metrics_and_request_id() {
    let app = api::router();

    // 1. Valid x-request-id is echoed back
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/ready")
                .header("x-request-id", "req-abc-123")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok()),
        Some("req-abc-123")
    );

    // 2. Invalid x-request-id is replaced
    let res2 = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/health")
                .header("x-request-id", "bad id with spaces!")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let echoed = res2
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .expect("generated id");
    assert_ne!(echoed, "bad id with spaces!");

    // 3. /metrics returns Prometheus counters
    let res3 = app
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(res3.status(), StatusCode::OK);
    let body = http_body_util::BodyExt::collect(res3.into_body())
        .await
        .expect("body")
        .to_bytes();
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("http_requests_total"));
    assert!(text.contains("process_uptime_seconds"));
}
