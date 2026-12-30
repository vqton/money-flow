//! Subledger-aware Opening Balance Cutover (`131`/`331` AR/AP & `15x` Inventory).

pub mod handlers;
pub mod persistence;
pub mod validation;

pub use handlers::{
    OpeningBalanceRow, OpeningBalancesRequest, get_opening_balances, post_opening_balances,
    split_debit_credit_net, validate_opening_rows,
};
pub use persistence::{persist_opening_subledgers_in_tx, reverse_prior_opening_if_safe_in_tx};
pub use validation::{
    build_opening_cutover_lines, compute_opening_payload_hash, is_control_opening_account,
    resolve_arap_vnd_amounts,
};

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Opening AR/AP partner item input (`131*` / `331*`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OpeningArApItemInput {
    /// `CUSTOMER` or `SUPPLIER`.
    pub partner_type: String,
    /// Partner ID (`customers.id` or `suppliers.id`).
    pub partner_id: i64,
    /// Control account code (`131*` for `CUSTOMER`, `331*` for `SUPPLIER`).
    pub account_code: String,
    /// External reference / invoice number at cutover.
    #[serde(default)]
    pub reference_no: String,
    /// Currency code (`VND` default).
    #[serde(default = "default_currency")]
    pub currency_code: String,
    /// Exchange rate (`1` for `VND`).
    #[serde(default = "default_rate")]
    pub exchange_rate: Decimal,
    /// Optional foreign-currency amount when `currency_code != "VND"`.
    #[serde(default)]
    pub foreign_amount: Option<Decimal>,
    /// Opening debit balance in VND (`>= 0`).
    #[serde(default)]
    pub debit: Decimal,
    /// Opening credit balance in VND (`>= 0`).
    #[serde(default)]
    pub credit: Decimal,
}

/// Opening Inventory warehouse/item balance input (`151`–`153`, `155`–`158`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OpeningInventoryItemInput {
    /// Warehouse ID (`warehouses.id`).
    pub warehouse_id: i64,
    /// Item ID (`items.id`).
    pub item_id: i64,
    /// Inventory GL account (`1561`, `152`, etc.).
    pub account_code: String,
    /// Opening quantity on hand (`>= 0`).
    pub qty_on_hand: Decimal,
    /// Opening total inventory value in VND (`>= 0`).
    pub total_value: Decimal,
}

fn default_currency() -> String {
    "VND".to_string()
}

fn default_rate() -> Decimal {
    Decimal::ONE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_account_guard_rejects_naked_131_331_15x() {
        assert!(is_control_opening_account("131"));
        assert!(is_control_opening_account("1311"));
        assert!(is_control_opening_account("331"));
        assert!(is_control_opening_account("1561"));
        assert!(is_control_opening_account("152"));
        assert!(!is_control_opening_account("154"));
        assert!(!is_control_opening_account("1111"));
        assert!(!is_control_opening_account("4111"));

        let err = build_opening_cutover_lines(
            &[
                ("131".to_string(), Decimal::new(1000, 0), Decimal::ZERO),
                ("4111".to_string(), Decimal::ZERO, Decimal::new(1000, 0)),
            ],
            &[],
            &[],
        )
        .expect_err("naked 131 must fail");
        assert!(
            err.to_string()
                .contains("CONTROL_ACCOUNT_REQUIRES_SUBLEDGER")
        );
    }

    #[test]
    fn subledger_rollup_balances_gl_cutover() {
        let lines = build_opening_cutover_lines(
            &[
                ("1111".to_string(), Decimal::new(500, 0), Decimal::ZERO),
                ("4111".to_string(), Decimal::ZERO, Decimal::new(1150, 0)),
            ],
            &[
                OpeningArApItemInput {
                    partner_type: "CUSTOMER".to_string(),
                    partner_id: 1,
                    account_code: "131".to_string(),
                    reference_no: "OB-1".to_string(),
                    currency_code: "USD".to_string(),
                    exchange_rate: Decimal::new(25, 0),
                    foreign_amount: Some(Decimal::new(10, 0)),
                    debit: Decimal::ZERO,
                    credit: Decimal::ZERO,
                },
                OpeningArApItemInput {
                    partner_type: "SUPPLIER".to_string(),
                    partner_id: 2,
                    account_code: "331".to_string(),
                    reference_no: "OB-2".to_string(),
                    currency_code: "VND".to_string(),
                    exchange_rate: Decimal::ONE,
                    foreign_amount: None,
                    debit: Decimal::ZERO,
                    credit: Decimal::new(100, 0),
                },
            ],
            &[OpeningInventoryItemInput {
                warehouse_id: 1,
                item_id: 1,
                account_code: "1561".to_string(),
                qty_on_hand: Decimal::new(10, 0),
                total_value: Decimal::new(500, 0),
            }],
        )
        .expect("balanced cutover with FX rollup");
        let total_dr: Decimal = lines.iter().map(|l| l.debit).sum();
        let total_cr: Decimal = lines.iter().map(|l| l.credit).sum();
        assert_eq!(total_dr, Decimal::new(1250, 0));
        assert_eq!(total_cr, Decimal::new(1250, 0));
    }
}
