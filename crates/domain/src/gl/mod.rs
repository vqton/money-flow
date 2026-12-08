//! General Ledger (`GL`) pure domain types and double-entry invariants (`SPEC-GL-001`).

pub mod account;
pub mod period;
pub mod trial_balance;

use serde::{Deserialize, Serialize};

use crate::{AccountingError, Money};

/// Single debit or credit line inside an accounting voucher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoucherLine {
    /// Chart of Accounts code (e.g. `1111`, `5111`).
    pub account_code: String,
    /// Debit amount (non-negative).
    pub debit: Money,
    /// Credit amount (non-negative).
    pub credit: Money,
}

impl VoucherLine {
    /// Constructs a [`VoucherLine`].
    #[must_use]
    pub fn new(account_code: impl Into<String>, debit: Money, credit: Money) -> Self {
        Self {
            account_code: account_code.into(),
            debit,
            credit,
        }
    }
}

/// Non-destructive voucher lifecycle (`DRAFT -> POSTED -> VOIDED`, `INV-05`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoucherStatus {
    /// Unposted draft.
    Draft,
    /// Posted with gap-free server-assigned `voucher_number`.
    Posted {
        /// Official gap-free voucher number (`{TYPE}-{YYYYMM}-{NNNN}`).
        voucher_number: String,
    },
    /// Voided non-destructively with audit reason.
    Voided {
        /// Official voucher number prior to void.
        voucher_number: String,
        /// Mandatory non-empty void reason.
        reason: String,
    },
}

impl VoucherStatus {
    /// Transitions `Draft -> Posted` with server-assigned `voucher_number`.
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::AlreadyVoided`] if already voided, or [`AccountingError::EmptyAccount`] if `voucher_number` is blank.
    pub fn post(self, voucher_number: String) -> Result<Self, AccountingError> {
        if voucher_number.trim().is_empty() {
            return Err(AccountingError::EmptyAccount);
        }
        match self {
            Self::Draft => Ok(Self::Posted { voucher_number }),
            Self::Posted { .. } | Self::Voided { .. } => Err(AccountingError::AlreadyVoided),
        }
    }

    /// Transitions `Posted -> Voided` with mandatory non-empty `reason`.
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::VoidMetadataMissing`] if `reason` is blank, or [`AccountingError::AlreadyVoided`] if not `Posted`.
    pub fn void(self, reason: &str) -> Result<Self, AccountingError> {
        let trimmed = reason.trim();
        if trimmed.is_empty() {
            return Err(AccountingError::VoidMetadataMissing);
        }
        match self {
            Self::Posted { voucher_number } => Ok(Self::Voided {
                voucher_number,
                reason: trimmed.to_owned(),
            }),
            Self::Draft | Self::Voided { .. } => Err(AccountingError::AlreadyVoided),
        }
    }
}

/// Validates double-entry invariants (`AGENTS.md` §4.2, `SPEC-GL-001` `INV-02`) and returns
/// the balanced total amount.
///
/// # Errors
///
/// Returns [`AccountingError`] if any line or sum violates double-entry equilibrium.
pub fn validate_voucher(lines: &[VoucherLine]) -> Result<Money, AccountingError> {
    if lines.len() < 2 {
        return Err(AccountingError::TooFewLines);
    }

    let mut total_debit = Money::ZERO;
    let mut total_credit = Money::ZERO;

    for line in lines {
        if line.account_code.trim().is_empty() {
            return Err(AccountingError::EmptyAccount);
        }
        if line.debit.is_negative() || line.credit.is_negative() {
            return Err(AccountingError::NegativeAmount);
        }
        if !line.debit.is_zero() && !line.credit.is_zero() {
            return Err(AccountingError::DualSide);
        }
        if line.debit.is_zero() && line.credit.is_zero() {
            return Err(AccountingError::ZeroLine);
        }
        total_debit = total_debit.checked_add(line.debit)?;
        total_credit = total_credit.checked_add(line.credit)?;
    }

    if total_debit != total_credit || total_debit.is_zero() {
        return Err(AccountingError::Unbalanced);
    }

    Ok(total_debit)
}
