//! Accounts Payable (AP) domain entities and invariants (`SPEC-AP-001`).

use crate::error::AccountingError;
use crate::ids::CompanyId;
use crate::money::Money;
use rust_decimal::Decimal;

/// Supplier master record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Supplier {
    pub id: i64,
    pub company_id: CompanyId,
    pub tax_code: String,
    pub name: String,
    pub is_foreign: bool,
    pub is_related_party: bool,
    pub active: bool,
}

/// 3-way match comparison input (PO vs Goods Receipt vs Vendor Bill).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreeWayMatchInput {
    pub po_qty: Decimal,
    pub gr_qty: Decimal,
    pub bill_qty: Decimal,
    pub po_unit_price: Money,
    pub bill_unit_price: Money,
}

/// Validates `INV-AP-01`: PO, GR, and Vendor Bill quantities and unit prices must match
/// unless `chief_override` is true.
pub fn validate_three_way_match(
    input: &ThreeWayMatchInput,
    chief_override: bool,
) -> Result<(), AccountingError> {
    if input.po_qty <= Decimal::ZERO
        || input.gr_qty <= Decimal::ZERO
        || input.bill_qty <= Decimal::ZERO
    {
        return Err(AccountingError::InvalidAmount);
    }
    let qty_match = input.po_qty == input.gr_qty && input.gr_qty == input.bill_qty;
    let price_match = input.po_unit_price == input.bill_unit_price;
    if (!qty_match || !price_match) && !chief_override {
        return Err(AccountingError::ThreeWayMatchMismatch);
    }
    Ok(())
}

/// Standard aging bucket (`Current`, `1-30`, `31-60`, `61-90`, `90+`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgingBucket {
    Current,
    Days1To30,
    Days31To60,
    Days61To90,
    DaysOver90,
}

/// Classifies overdue days into an `AgingBucket`.
pub fn classify_aging_bucket(overdue_days: i64) -> AgingBucket {
    if overdue_days <= 0 {
        AgingBucket::Current
    } else if overdue_days <= 30 {
        AgingBucket::Days1To30
    } else if overdue_days <= 60 {
        AgingBucket::Days31To60
    } else if overdue_days <= 90 {
        AgingBucket::Days61To90
    } else {
        AgingBucket::DaysOver90
    }
}
