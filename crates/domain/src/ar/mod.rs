//! Accounts Receivable (AR) domain entities and invariants (`SPEC-AR-001`).

use crate::error::AccountingError;
use crate::ids::CompanyId;
use crate::money::Money;

/// Customer master record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Customer {
    pub id: i64,
    pub company_id: CompanyId,
    pub tax_code: String,
    pub name: String,
    pub credit_limit: Money,
    pub payment_terms_days: i64,
    pub active: bool,
}

/// Revenue recognition mode per `NĐ 254/2026 Đ9.2` (`BR-AR-001`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RevenueRecognitionMode {
    /// Immediate revenue (`511`) + output VAT (`3331`).
    Immediate,
    /// Advance collection: unearned revenue (`3387`) + output VAT (`3331`) immediately.
    Deferred3387,
}

/// Validates `INV-AR-01`: posting an invoice must not exceed `credit_limit`
/// (when `credit_limit > 0`) unless `chief_override` is true.
pub fn validate_credit_limit(
    credit_limit: Money,
    current_outstanding: Money,
    invoice_total: Money,
    chief_override: bool,
) -> Result<(), AccountingError> {
    if credit_limit.is_zero() {
        return Ok(());
    }
    let projected = current_outstanding.checked_add(invoice_total)?;
    if projected.as_decimal() > credit_limit.as_decimal() && !chief_override {
        return Err(AccountingError::CreditLimitExceeded);
    }
    Ok(())
}
