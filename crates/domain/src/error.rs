//! Pure domain error types.

use thiserror::Error;

/// Core accounting invariant and authorization error.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AccountingError {
    /// Voucher contains fewer than 2 lines.
    #[error("voucher must contain at least 2 lines")]
    TooFewLines,

    /// Monetary amount is negative.
    #[error("monetary amount must be non-negative")]
    NegativeAmount,

    /// Monetary amount text cannot be parsed as an exact base-10 decimal.
    #[error("monetary amount format is invalid")]
    InvalidAmount,

    /// Monetary addition or subtraction overflowed [`rust_decimal::Decimal`] bounds.
    #[error("monetary arithmetic overflow")]
    ArithmeticOverflow,

    /// Single voucher line carries both debit and credit amounts.
    #[error("voucher line cannot have both debit and credit > 0")]
    DualSide,

    /// Single voucher line has zero debit and zero credit.
    #[error("voucher line cannot be zero on both debit and credit")]
    ZeroLine,

    /// Account code is empty or whitespace.
    #[error("account code must not be empty")]
    EmptyAccount,

    /// Total debits do not equal total credits or sum is not positive.
    #[error("voucher debits and credits must balance and be > 0")]
    Unbalanced,

    /// Attempted to mutate a closed accounting period.
    #[error("accounting period {0} is closed")]
    PeriodClosed(String),

    /// Tenant `company_id` mismatch or unauthorized cross-tenant access.
    #[error("tenant mismatch")]
    TenantMismatch,

    /// Voucher has already been voided.
    #[error("voucher is already voided")]
    AlreadyVoided,

    /// Void operation is missing required actor or reason metadata.
    #[error("void metadata (actor and reason) is required")]
    VoidMetadataMissing,

    /// Requested period transition is a no-op (already in target state).
    #[error("accounting period is already in the requested state")]
    PeriodStateUnchanged,

    /// Cash or bank outflow exceeds available balance and configured overdraft limit (`BR-CASH-001`).
    #[error("negative cash balance on account {0}")]
    NegativeCashBalance(String),

    /// 3-way match quantity or price mismatch without ChiefAccountant approval (`INV-AP-01`).
    #[error("3-way match mismatch requires ChiefAccountant approval")]
    ThreeWayMatchMismatch,

    /// Customer credit limit exceeded without ChiefAccountant override (`INV-AR-01`).
    #[error("customer credit limit exceeded; ChiefAccountant override required")]
    CreditLimitExceeded,
}
