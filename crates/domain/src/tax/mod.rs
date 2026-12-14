//! Statutory Tax (`VAT`, `CIT`, `READY_TO_SIGN` XML) domain logic (`SPEC-TAX-001`).

use crate::error::AccountingError;
use crate::money::Money;
use rust_decimal::{Decimal, RoundingStrategy};

/// CIT statutory rate tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CitTier {
    Micro15,
    Small17,
    Standard20,
}

/// Returns standard VAT rate (`0.08` before `2027-01-01`, `0.10` from `2027-01-01`).
pub fn vat_rate_for_date(iso_date: &str, eligible_for_reduction: bool) -> Decimal {
    if eligible_for_reduction && iso_date < "2027-01-01" {
        Decimal::new(8, 2)
    } else {
        Decimal::new(10, 2)
    }
}

/// Computes CIT payable (`15%`, `17%`, or `20%`) rounded half-up to 0 decimals.
pub fn compute_cit(taxable_income: Money, tier: CitTier) -> Result<Money, AccountingError> {
    if taxable_income.as_decimal() < Decimal::ZERO {
        return Err(AccountingError::NegativeAmount);
    }
    let rate = match tier {
        CitTier::Micro15 => Decimal::new(15, 2),
        CitTier::Small17 => Decimal::new(17, 2),
        CitTier::Standard20 => Decimal::new(20, 2),
    };
    let cit = (taxable_income.as_decimal() * rate)
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    Ok(Money::from_decimal(cit))
}
