//! Mid-year cutover & opening balance `0 VND` tie-out (`SPEC-MIG-001`).

use crate::error::AccountingError;
use crate::money::Money;
use rust_decimal::Decimal;

/// Opening balance line for migration cutover.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpeningBalanceLine {
    pub account_code: String,
    pub debit: Money,
    pub credit: Money,
}

/// Validates `INV-MIG-01`: `sum(debit) == sum(credit)` (`0 VND` tie-out) and non-negative lines.
pub fn validate_opening_cutover(lines: &[OpeningBalanceLine]) -> Result<Money, AccountingError> {
    if lines.is_empty() {
        return Err(AccountingError::TooFewLines);
    }
    let mut total_debit = Decimal::ZERO;
    let mut total_credit = Decimal::ZERO;
    for line in lines {
        if line.account_code.trim().is_empty() {
            return Err(AccountingError::EmptyAccount);
        }
        let d = line.debit.as_decimal();
        let c = line.credit.as_decimal();
        if d < Decimal::ZERO || c < Decimal::ZERO {
            return Err(AccountingError::NegativeAmount);
        }
        if d > Decimal::ZERO && c > Decimal::ZERO {
            return Err(AccountingError::DualSide);
        }
        total_debit = total_debit
            .checked_add(d)
            .ok_or(AccountingError::ArithmeticOverflow)?;
        total_credit = total_credit
            .checked_add(c)
            .ok_or(AccountingError::ArithmeticOverflow)?;
    }
    if total_debit != total_credit || total_debit <= Decimal::ZERO {
        return Err(AccountingError::Unbalanced);
    }
    Ok(Money::from_decimal(total_debit))
}
