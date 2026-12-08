//! Pure RBAC roles and Segregation of Duties (`SoD`) specifications (`SPEC-FND-002`, `ADR-0006`).

use serde::{Deserialize, Serialize};

use crate::{AccountingError, Money, UserId};

/// Practice and statutory roles (`03-module-gl.md` §2, `SPEC-FND-002`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    /// Practice owner (read-only oversight; cannot post/void).
    FirmOwner,
    /// Chief Accountant (approves material posts, all voids, period close/reopen).
    ChiefAccountant,
    /// Client-facing Accountant (drafts and posts below materiality threshold).
    ClientAccountant,
    /// Junior Data Entry (creates drafts only).
    JuniorDataEntry,
    /// System Administrator (tenant/user provisioning only; forbidden from accounting ops).
    SystemAdmin,
    /// Auditor / Tax Officer (read-only).
    Auditor,
}

impl Role {
    /// Returns `true` if this role may create a `DRAFT` voucher.
    #[must_use]
    pub const fn can_create_draft(self) -> bool {
        matches!(
            self,
            Self::JuniorDataEntry | Self::ClientAccountant | Self::ChiefAccountant
        )
    }

    /// Returns `true` if this role may `POST` a voucher given `requires_chief`.
    #[must_use]
    pub const fn can_post(self, requires_chief: bool) -> bool {
        match self {
            Self::ChiefAccountant => true,
            Self::ClientAccountant => !requires_chief,
            _ => false,
        }
    }

    /// Returns `true` if this role may `VOID` a posted voucher.
    #[must_use]
    pub const fn can_void(self) -> bool {
        matches!(self, Self::ChiefAccountant)
    }

    /// Returns `true` if this role may close or reopen an accounting period.
    #[must_use]
    pub const fn can_close_period(self) -> bool {
        matches!(self, Self::ChiefAccountant)
    }
}

impl std::str::FromStr for Role {
    type Err = AccountingError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim() {
            "FirmOwner" => Ok(Self::FirmOwner),
            "ChiefAccountant" => Ok(Self::ChiefAccountant),
            "ClientAccountant" => Ok(Self::ClientAccountant),
            "JuniorDataEntry" => Ok(Self::JuniorDataEntry),
            "SystemAdmin" => Ok(Self::SystemAdmin),
            "Auditor" => Ok(Self::Auditor),
            _ => Err(AccountingError::TenantMismatch),
        }
    }
}

/// Voucher lifecycle operation subject to `SoD` threshold checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoucherOp {
    /// Posting a draft voucher to the general ledger.
    Post,
    /// Voiding a posted voucher.
    Void,
}

/// Returns `true` when `ChiefAccountant` approval is required (`ADR-0006`).
#[must_use]
pub fn requires_chief_approval(
    amount: Money,
    op: VoucherOp,
    approval_threshold: Option<Money>,
) -> bool {
    match op {
        VoucherOp::Void => true,
        VoucherOp::Post => match approval_threshold {
            None => true,
            Some(threshold) => amount >= threshold,
        },
    }
}

/// Enforces `Maker != Checker` whenever two-step approval applies (`ADR-0006`).
///
/// # Errors
///
/// Returns [`AccountingError::TenantMismatch`] if `maker_id == checker_id`.
pub fn validate_maker_checker(maker_id: UserId, checker_id: UserId) -> Result<(), AccountingError> {
    if maker_id == checker_id {
        return Err(AccountingError::TenantMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_from_str_parses_all_variants_and_rejects_unknown() {
        assert_eq!("FirmOwner".parse::<Role>(), Ok(Role::FirmOwner));
        assert_eq!(
            " ChiefAccountant ".parse::<Role>(),
            Ok(Role::ChiefAccountant)
        );
        assert_eq!(
            "ClientAccountant".parse::<Role>(),
            Ok(Role::ClientAccountant)
        );
        assert_eq!("JuniorDataEntry".parse::<Role>(), Ok(Role::JuniorDataEntry));
        assert_eq!("SystemAdmin".parse::<Role>(), Ok(Role::SystemAdmin));
        assert_eq!("Auditor".parse::<Role>(), Ok(Role::Auditor));
        assert_eq!(
            "UnknownRole".parse::<Role>(),
            Err(AccountingError::TenantMismatch)
        );
        assert_eq!("".parse::<Role>(), Err(AccountingError::TenantMismatch));
    }
}
