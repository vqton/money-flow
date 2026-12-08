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
