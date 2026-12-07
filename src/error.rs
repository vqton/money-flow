//! Domain and application error types.

use thiserror::Error;

/// Core accounting domain error.
#[derive(Debug, Error)]
pub enum AccountingError {
    /// Voucher failed double-entry or statutory invariant validation.
    #[error("invalid voucher: {0}")]
    InvalidVoucher(String),

    /// Attempted to mutate a closed accounting period.
    #[error("accounting period {year}-{month:02} is closed")]
    PeriodClosed {
        /// Fiscal year.
        year: i32,
        /// Fiscal month (1..=12).
        month: u8,
    },

    /// Segregation of Duties or authorization violation.
    #[error("forbidden: {0}")]
    Forbidden(String),
}
