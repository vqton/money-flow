//! Manufacturing & WIP costing domain logic (`SPEC-COST-001`, `154` / `621..627`).

use crate::error::AccountingError;
use crate::money::Money;

/// Accumulates `621 + 622 + 627` into `154` and computes finished goods cost (`154 -> 155`).
pub fn compute_finished_goods_cost(
    opening_wip_154: Money,
    direct_material_621: Money,
    direct_labor_622: Money,
    overhead_627: Money,
    closing_wip_154: Money,
) -> Result<Money, AccountingError> {
    let total_mfg = direct_material_621
        .checked_add(direct_labor_622)?
        .checked_add(overhead_627)?;
    let pool = opening_wip_154.checked_add(total_mfg)?;
    if closing_wip_154.as_decimal() > pool.as_decimal() {
        return Err(AccountingError::NegativeAmount);
    }
    Ok(Money::from_decimal(
        pool.as_decimal() - closing_wip_154.as_decimal(),
    ))
}
