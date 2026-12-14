//! Fixed Assets & Depreciation domain logic (`SPEC-FA-001`, `TT 45/2013`).

use crate::error::AccountingError;
use crate::money::Money;
use rust_decimal::{Decimal, RoundingStrategy};

/// Statutory cap for passenger cars under 9 seats (`1,600,000,000 VND`).
pub const PASSENGER_CAR_TAX_CAP_VND: i64 = 1_600_000_000;

/// Computes tax-deductible depreciable basis (`INV-FA-01`).
pub fn tax_depreciable_basis(cost: Money, is_passenger_car_under_9_seats: bool) -> Money {
    if !is_passenger_car_under_9_seats {
        return cost;
    }
    let cap = Decimal::from(PASSENGER_CAR_TAX_CAP_VND);
    if cost.as_decimal() > cap {
        Money::from_decimal(cap)
    } else {
        cost
    }
}

/// Computes straight-line monthly depreciation (`TT 45/2013`), rounded half-up to 0 decimals.
pub fn monthly_straight_line_depreciation(
    depreciable_basis: Money,
    useful_life_months: i64,
) -> Result<Money, AccountingError> {
    if useful_life_months <= 0 {
        return Err(AccountingError::InvalidAmount);
    }
    let monthly = (depreciable_basis.as_decimal() / Decimal::from(useful_life_months))
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    Ok(Money::from_decimal(monthly))
}
