//! Unified API error mapping (Anti-Corruption Layer).

use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use thiserror::Error;

/// Domain and application errors mapped to structured HTTP JSON responses.
#[derive(Debug, Error)]
pub enum ApiError {
    /// Requested resource was not found.
    #[error("{0}")]
    NotFound(String),

    /// Input or business invariant validation failed.
    #[error("{0}")]
    UnprocessableEntity(String),

    /// Idempotency or state conflict.
    #[error("{0}")]
    Conflict(String),

    /// Authentication failure.
    #[error("{0}")]
    Unauthorized(String),

    /// Authorization / RBAC failure.
    #[error("{0}")]
    Forbidden(String),

    /// Too many requests (rate limit exceeded).
    #[error("{0}")]
    TooManyRequests(String),

    /// Upstream external service unreachable or returned an error.
    #[error("{0}")]
    BadGateway(String),

    /// Unexpected internal failure.
    #[error("internal server error")]
    Internal(String),
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'a str,
    message: String,
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match self {
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::UnprocessableEntity(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::BadGateway(_) => StatusCode::BAD_GATEWAY,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let code = match self {
            Self::NotFound(_) => "NOT_FOUND",
            Self::UnprocessableEntity(_) => "UNPROCESSABLE_ENTITY",
            Self::Conflict(_) => "CONFLICT",
            Self::Unauthorized(_) => "UNAUTHORIZED",
            Self::Forbidden(_) => "FORBIDDEN",
            Self::TooManyRequests(_) => "TOO_MANY_REQUESTS",
            Self::BadGateway(_) => "UPSTREAM_UNAVAILABLE",
            Self::Internal(detail) => {
                tracing::error!(error = %detail, "internal server error");
                "INTERNAL_ERROR"
            }
        };
        HttpResponse::build(self.status_code()).json(ErrorBody {
            code,
            message: self.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::body::to_bytes;

    #[actix_web::test]
    async fn internal_error_does_not_leak_database_details() {
        let err = ApiError::Internal(
            "error connecting to postgres://dev:secret@127.0.0.1:5432/accounting_client_0300000001"
                .to_string(),
        );
        let resp = err.error_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = to_bytes(resp.into_body()).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert!(text.contains("INTERNAL_ERROR"));
        assert!(text.contains("internal server error"));
        assert!(!text.contains("postgres://"));
        assert!(!text.contains("secret"));
    }
}
