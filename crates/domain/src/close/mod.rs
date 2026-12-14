//! Period/Year-End Close (`911 -> 421`) domain logic (`SPEC-CLOSE-001`).

use crate::error::AccountingError;
use crate::money::Money;

/// Computes net profit/loss (`911 -> 421`) from total revenue and total expense.
pub fn compute_net_profit_421(
    total_revenue: Money,
    total_expense: Money,
) -> Result<Money, AccountingError> {
    if total_revenue.as_decimal() < rust_decimal::Decimal::ZERO
        || total_expense.as_decimal() < rust_decimal::Decimal::ZERO
    {
        return Err(AccountingError::NegativeAmount);
    }
    Ok(Money::from_decimal(
        total_revenue.as_decimal() - total_expense.as_decimal(),
    ))
}
