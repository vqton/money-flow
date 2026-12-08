//! Application-layer error types.

use domain::AccountingError;
use thiserror::Error;

/// Application-layer error returned by `crates/app` use-cases.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AppError {
    /// Pure domain invariant violation from `crates/domain`.
    #[error(transparent)]
    Domain(#[from] AccountingError),

    /// Caller lacks required RBAC role or violates `Maker != Checker` SoD (`403`).
    #[error("forbidden: {0}")]
    Forbidden(String),

    /// Target entity (company, voucher, period) does not exist (`404`).
    #[error("not found: {0}")]
    NotFound(String),

    /// Invalid lifecycle transition or state conflict (`409`).
    #[error("conflict: {0}")]
    Conflict(String),

    /// Application input or master-data validation failure (`400`).
    #[error("validation error: {0}")]
    Validation(String),

    /// Persistence or port adapter failure (`500`).
    #[error("storage error: {0}")]
    Storage(String),
}
