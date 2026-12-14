//! Inventory costing & NRV domain logic (`SPEC-INV-001`).

use crate::error::AccountingError;
use crate::money::Money;
use rust_decimal::{Decimal, RoundingStrategy};

/// Supported Vietnamese statutory inventory costing methods (`TT 99/2025`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostingMethod {
    Fifo,
    WeightedAveragePerpetual,
    WeightedAverageMonthly,
    SpecificIdentification,
}

/// Computes weighted-average unit cost rounded half-up to 0 decimals (VND).
pub fn weighted_average_unit_cost(
    total_cost: Money,
    total_qty: Decimal,
) -> Result<Money, AccountingError> {
    if total_qty <= Decimal::ZERO {
        return Err(AccountingError::InvalidAmount);
    }
    let unit = (total_cost.as_decimal() / total_qty)
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    Ok(Money::from_decimal(unit))
}

/// Computes NRV write-down provision (`TT 48/2019` + `TT 24/2022`): `max(0, carrying_cost - nrv)`.
pub fn compute_nrv_provision(carrying_cost: Money, nrv: Money) -> Money {
    let diff = carrying_cost.as_decimal() - nrv.as_decimal();
    if diff > Decimal::ZERO {
        Money::from_decimal(diff)
    } else {
        Money::from_decimal(Decimal::ZERO)
    }
}
