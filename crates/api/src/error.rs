//! Structured JSON `ApiError` translating [`domain::AccountingError`] to HTTP status codes.

use app::AppError;
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use domain::AccountingError;
use serde::Serialize;

/// JSON error body returned by all API endpoints.
#[derive(Debug, Serialize)]
pub struct ApiErrorBody {
    /// Machine-readable error code.
    pub code: &'static str,
    /// Human-readable diagnostic message.
    pub message: String,
}

/// HTTP error type implementing Axum's [`IntoResponse`].
#[derive(Debug)]
pub struct ApiError {
    /// HTTP status code.
    pub status: StatusCode,
    /// Machine-readable error code.
    pub code: &'static str,
    /// Human-readable diagnostic message.
    pub message: String,
}

impl ApiError {
    /// Constructs a `401 Unauthorized` error.
    #[must_use]
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            code: "UNAUTHORIZED",
            message: message.into(),
        }
    }

    /// Constructs a `403 Forbidden` error.
    #[must_use]
    pub fn forbidden(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            code: "FORBIDDEN",
            message: message.into(),
        }
    }

    /// Constructs a generic `500 Internal Server Error` without exposing internal details.
    #[must_use]
    pub fn internal() -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "INTERNAL_ERROR",
            message: "internal server error".to_owned(),
        }
    }
}

impl From<AccountingError> for ApiError {
    fn from(err: AccountingError) -> Self {
        match err {
            AccountingError::PeriodClosed(_) => Self {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "PERIOD_CLOSED",
                message: err.to_string(),
            },
            AccountingError::NegativeCashBalance(_) => Self {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "NEGATIVE_CASH_BALANCE",
                message: err.to_string(),
            },
            AccountingError::ArithmeticOverflow => Self {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "ARITHMETIC_OVERFLOW",
                message: err.to_string(),
            },
            AccountingError::TenantMismatch => Self {
                status: StatusCode::FORBIDDEN,
                code: "TENANT_MISMATCH",
                message: err.to_string(),
            },
            AccountingError::AlreadyVoided | AccountingError::PeriodStateUnchanged => Self {
                status: StatusCode::CONFLICT,
                code: "CONFLICT",
                message: err.to_string(),
            },
            AccountingError::TooFewLines
            | AccountingError::NegativeAmount
            | AccountingError::InvalidAmount
            | AccountingError::DualSide
            | AccountingError::ZeroLine
            | AccountingError::EmptyAccount
            | AccountingError::Unbalanced
            | AccountingError::VoidMetadataMissing => Self {
                status: StatusCode::BAD_REQUEST,
                code: "INVALID_VOUCHER",
                message: err.to_string(),
            },
            AccountingError::ThreeWayMatchMismatch => Self {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "THREE_WAY_MATCH_MISMATCH",
                message: err.to_string(),
            },
            AccountingError::CreditLimitExceeded => Self {
                status: StatusCode::UNPROCESSABLE_ENTITY,
                code: "CREDIT_LIMIT_EXCEEDED",
                message: err.to_string(),
            },
        }
    }
}

impl From<AppError> for ApiError {
    fn from(err: AppError) -> Self {
        match err {
            AppError::Domain(inner) => inner.into(),
            AppError::Forbidden(message) => Self::forbidden(message),
            AppError::NotFound(message) => Self {
                status: StatusCode::NOT_FOUND,
                code: "NOT_FOUND",
                message,
            },
            AppError::Conflict(message) => Self {
                status: StatusCode::CONFLICT,
                code: "CONFLICT",
                message,
            },
            AppError::Validation(message) => Self {
                status: StatusCode::BAD_REQUEST,
                code: "VALIDATION_ERROR",
                message,
            },
            AppError::Storage(_) => Self::internal(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ApiErrorBody {
            code: self.code,
            message: self.message,
        };
        (self.status, Json(body)).into_response()
    }
}
