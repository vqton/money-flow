//! E-Invoice online-only domain logic (`SPEC-EINV-001`, `NĐ 254/2026`, `TT 91/2026`).

use crate::error::AccountingError;

/// E-Invoice lifecycle status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EInvoiceStatus {
    Draft,
    Issued,
    Adjusted,
    Cancelled,
}

/// Validates `INV-EINV-01`: e-invoice issuance is online-only.
pub fn ensure_online_for_issuance(is_online: bool) -> Result<(), AccountingError> {
    if !is_online {
        return Err(AccountingError::PeriodStateUnchanged);
    }
    Ok(())
}
