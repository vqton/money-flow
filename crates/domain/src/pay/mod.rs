//! Payroll (`BHXH 41/2024` + `PIT 109/2025`) domain logic (`SPEC-PAY-001`).

use crate::error::AccountingError;
use crate::money::Money;
use rust_decimal::{Decimal, RoundingStrategy};

/// Employee & Employer statutory insurance contributions (`BHXH 41/2024`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsuranceBreakdown {
    pub employee_10_5: Money,
    pub employer_21_5: Money,
}

/// Computes `BHXH` (`10.5%` employee, `21.5%` employer) rounded half-up to 0 decimals.
pub fn compute_insurance(insurable_salary: Money) -> Result<InsuranceBreakdown, AccountingError> {
    if insurable_salary.as_decimal() < Decimal::ZERO {
        return Err(AccountingError::NegativeAmount);
    }
    let emp = (insurable_salary.as_decimal() * Decimal::new(105, 3))
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    let er = (insurable_salary.as_decimal() * Decimal::new(215, 3))
        .round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
    Ok(InsuranceBreakdown {
        employee_10_5: Money::from_decimal(emp),
        employer_21_5: Money::from_decimal(er),
    })
}

/// Computes progressive PIT (`5% / 10% / 15% / 20% / 25% / 30% / 35%` brackets, million VND).
pub fn compute_pit(taxable_income: Money) -> Result<Money, AccountingError> {
    let inc = taxable_income.as_decimal();
    if inc <= Decimal::ZERO {
        return Ok(Money::from_decimal(Decimal::ZERO));
    }
    let m = Decimal::from(1_000_000);
    let brackets: &[(Decimal, Decimal)] = &[
        (Decimal::from(5) * m, Decimal::new(5, 2)),
        (Decimal::from(5) * m, Decimal::new(10, 2)),
        (Decimal::from(8) * m, Decimal::new(15, 2)),
        (Decimal::from(14) * m, Decimal::new(20, 2)),
        (Decimal::from(20) * m, Decimal::new(25, 2)),
        (Decimal::from(28) * m, Decimal::new(30, 2)),
    ];
    let mut remaining = inc;
    let mut tax = Decimal::ZERO;
    for (width, rate) in brackets {
        if remaining <= Decimal::ZERO {
            break;
        }
        let slice = remaining.min(*width);
        tax += slice * *rate;
        remaining -= slice;
    }
    if remaining > Decimal::ZERO {
        tax += remaining * Decimal::new(35, 2);
    }
    Ok(Money::from_decimal(tax.round_dp_with_strategy(
        0,
        RoundingStrategy::MidpointAwayFromZero,
    )))
}
