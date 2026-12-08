#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    InvalidInput(String),
    Unauthorized,
    NotFound,
    Conflict(String),
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: u16,
    pub code: &'static str,
    pub message: String,
}

/// Anti-corruption layer: exhaustive mapping from `AppError` to HTTP status + safe message.
impl From<AppError> for ApiError {
    fn from(err: AppError) -> Self {
        match err {
            AppError::InvalidInput(msg) => Self {
                status: 422,
                code: "VALIDATION_ERROR",
                message: msg,
            },
            AppError::Unauthorized => Self {
                status: 401,
                code: "UNAUTHORIZED",
                message: "authentication required".to_string(),
            },
            AppError::NotFound => Self {
                status: 404,
                code: "NOT_FOUND",
                message: "resource not found".to_string(),
            },
            AppError::Conflict(msg) => Self {
                status: 409,
                code: "CONFLICT",
                message: msg,
            },
            AppError::Internal => Self {
                status: 500,
                code: "INTERNAL_ERROR",
                message: "internal server error".to_string(),
            },
        }
    }
}
