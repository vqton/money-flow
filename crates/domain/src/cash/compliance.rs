//! Pure Cash & Bank compliance invariants (`BR-CASH-001` negative cash, `BR-CASH-002` 5M VND non-cash).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::cash::voucher::{CashVoucherKind, PaymentMethod};
use crate::{AccountingError, Money};

/// Statutory Vietnamese non-cash payment threshold in VND (`NĐ 181/2025 Đ26`, `NĐ 320/2025`).
pub const NON_CASH_THRESHOLD_VND: i64 = 5_000_000;

/// Tax deductibility assessment for a cash or bank voucher (`BR-CASH-002`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ComplianceAssessment {
    /// Whether input VAT remains eligible for deduction (`NĐ 181/2025 Đ26`).
    pub vat_deductible: bool,
    /// Whether the expense remains eligible for CIT deduction (`NĐ 320/2025`).
    pub cit_deductible: bool,
    /// Whether the `>= 5,000,000 VND` cash threshold was triggered.
    pub exceeds_threshold: bool,
    /// Aggregated daily cash outflow to the supplier (or single payment if no supplier tax code).
    pub aggregated_daily_cash_vnd: Money,
    /// Machine-readable reason code when flagged (`None` when compliant).
    pub reason_code: Option<&'static str>,
}

/// Deferred-payment compliance status at a settlement review date (`NĐ 144/2026 Đ4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeferredPaymentStatus {
    /// Within due date, below `5,000,000 VND`, or settled with non-cash proof.
    Compliant,
    /// `>= 5,000,000 VND` past contractual due date without non-cash proof; VAT reduction required.
    AdjustmentRequiredVatReduction,
}

/// Enforces negative-cash / overdraft prevention (`BR-CASH-001`).
///
/// Computes `available = current_balance + overdraft_limit` and returns the post-outflow balance
/// (`current_balance - outflow_amount`) if `outflow_amount <= available`.
///
/// # Errors
///
/// - [`AccountingError::EmptyAccount`] if `account_code` is blank.
/// - [`AccountingError::NegativeAmount`] if `outflow_amount < 0` or `overdraft_limit < 0`.
/// - [`AccountingError::ArithmeticOverflow`] on decimal overflow.
/// - [`AccountingError::NegativeCashBalance`] if `outflow_amount > available`.
pub fn validate_sufficient_balance(
    account_code: &str,
    current_balance: Money,
    outflow_amount: Money,
    overdraft_limit: Money,
) -> Result<Money, AccountingError> {
    let trimmed = account_code.trim();
    if trimmed.is_empty() {
        return Err(AccountingError::EmptyAccount);
    }
    if outflow_amount.is_negative() || overdraft_limit.is_negative() {
        return Err(AccountingError::NegativeAmount);
    }

    let available = current_balance.checked_add(overdraft_limit)?;
    if outflow_amount > available {
        return Err(AccountingError::NegativeCashBalance(trimmed.to_owned()));
    }
    current_balance.checked_sub(outflow_amount)
}

/// Evaluates `5,000,000 VND` non-cash VAT and CIT compliance (`BR-CASH-002`).
///
/// - Inflows (`PT`, `BC`) and bank outflows (`BN`) always pass (`vat_deductible = true`,
///   `cit_deductible = true`, `aggregated_daily_cash_vnd = Money::ZERO`).
/// - Cash outflows (`PC`) check single-voucher `amount_vnd >= 5,000,000` and, when
///   `has_supplier_tax_code` is `true`, same-day/same-supplier aggregate
///   `same_day_prior_cash_total + amount_vnd >= 5,000,000`.
///
/// # Errors
///
/// Returns [`AccountingError::NegativeAmount`] if `amount_vnd < 0` or
/// `same_day_prior_cash_total < 0`, or [`AccountingError::ArithmeticOverflow`] on decimal overflow.
pub fn evaluate_non_cash_compliance(
    kind: CashVoucherKind,
    amount_vnd: Money,
    same_day_prior_cash_total: Money,
    has_supplier_tax_code: bool,
) -> Result<ComplianceAssessment, AccountingError> {
    if amount_vnd.is_negative() || same_day_prior_cash_total.is_negative() {
        return Err(AccountingError::NegativeAmount);
    }

    if !kind.is_outflow() || kind.payment_method() == PaymentMethod::Bank {
        return Ok(ComplianceAssessment {
            vat_deductible: true,
            cit_deductible: true,
            exceeds_threshold: false,
            aggregated_daily_cash_vnd: Money::ZERO,
            reason_code: None,
        });
    }

    let threshold = Money::from_decimal(Decimal::new(NON_CASH_THRESHOLD_VND, 0));
    let aggregated = same_day_prior_cash_total.checked_add(amount_vnd)?;
    let tracked_total = if has_supplier_tax_code {
        aggregated
    } else {
        amount_vnd
    };

    if amount_vnd >= threshold {
        Ok(ComplianceAssessment {
            vat_deductible: false,
            cit_deductible: false,
            exceeds_threshold: true,
            aggregated_daily_cash_vnd: tracked_total,
            reason_code: Some("CASH_SINGLE_GE_5M_VND"),
        })
    } else if has_supplier_tax_code && aggregated >= threshold {
        Ok(ComplianceAssessment {
            vat_deductible: false,
            cit_deductible: false,
            exceeds_threshold: true,
            aggregated_daily_cash_vnd: aggregated,
            reason_code: Some("CASH_DAILY_AGGREGATE_GE_5M_VND"),
        })
    } else {
        Ok(ComplianceAssessment {
            vat_deductible: true,
            cit_deductible: true,
            exceeds_threshold: false,
            aggregated_daily_cash_vnd: tracked_total,
            reason_code: None,
        })
    }
}

/// Evaluates overdue deferred-payment VAT compliance (`NĐ 144/2026/NĐ-CP Đ4`, `BR-CASH-002`).
///
/// Returns [`DeferredPaymentStatus::AdjustmentRequiredVatReduction`] when
/// `amount_vnd >= 5,000,000`, `as_of_date > due_date`, and `!has_non_cash_proof`.
///
/// # Errors
///
/// Returns [`AccountingError::NegativeAmount`] if `amount_vnd < 0`, or
/// [`AccountingError::InvalidAmount`] if `due_date` or `as_of_date` is not a valid `YYYY-MM-DD` date.
pub fn evaluate_deferred_overdue(
    amount_vnd: Money,
    due_date: &str,
    as_of_date: &str,
    has_non_cash_proof: bool,
) -> Result<DeferredPaymentStatus, AccountingError> {
    if amount_vnd.is_negative() {
        return Err(AccountingError::NegativeAmount);
    }
    let due = normalize_iso_date(due_date)?;
    let as_of = normalize_iso_date(as_of_date)?;
    let threshold = Money::from_decimal(Decimal::new(NON_CASH_THRESHOLD_VND, 0));

    if amount_vnd >= threshold && as_of > due && !has_non_cash_proof {
        Ok(DeferredPaymentStatus::AdjustmentRequiredVatReduction)
    } else {
        Ok(DeferredPaymentStatus::Compliant)
    }
}

fn normalize_iso_date(raw: &str) -> Result<&str, AccountingError> {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(AccountingError::InvalidAmount);
    }
    let year: i32 = trimmed[0..4]
        .parse()
        .map_err(|_| AccountingError::InvalidAmount)?;
    let month: u8 = trimmed[5..7]
        .parse()
        .map_err(|_| AccountingError::InvalidAmount)?;
    let day: u8 = trimmed[8..10]
        .parse()
        .map_err(|_| AccountingError::InvalidAmount)?;
    if !(1900..=9999).contains(&year) || !(1..=12).contains(&month) {
        return Err(AccountingError::InvalidAmount);
    }
    let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => return Err(AccountingError::InvalidAmount),
    };
    if !(1..=max_day).contains(&day) {
        return Err(AccountingError::InvalidAmount);
    }
    Ok(trimmed)
}
