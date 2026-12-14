//! Practice management, AML (`NĐ 132/2026 Đ35a`), and offboarding (`SPEC-PRAC-001`).

use crate::error::AccountingError;

/// Client offboarding lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffboardingStatus {
    Active,
    Offboarding,
    Offboarded,
}

/// Validates offboarding transition (`ACTIVE -> OFFBOARDING -> OFFBOARDED`).
pub fn validate_offboarding_transition(
    from: OffboardingStatus,
    to: OffboardingStatus,
) -> Result<(), AccountingError> {
    match (from, to) {
        (OffboardingStatus::Active, OffboardingStatus::Offboarding)
        | (OffboardingStatus::Offboarding, OffboardingStatus::Offboarded) => Ok(()),
        _ => Err(AccountingError::PeriodStateUnchanged),
    }
}
