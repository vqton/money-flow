//! Pure validation, control-account guard, FX VND conversion, and subledger-to-GL roll-up.

use crate::{
    accounting_core::{
        VoucherLineInput,
        opening_subledger::{OpeningArApItemInput, OpeningInventoryItemInput},
        validate_voucher_lines,
    },
    error::ApiError,
};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// Returns `true` if `code` is an AR/AP (`131*`, `331*`) or Inventory (`151`–`153`, `155`–`158`) control account.
/// `154` (WIP) is excluded.
pub fn is_control_opening_account(code: &str) -> bool {
    let c = code.trim();
    c.starts_with("131")
        || c.starts_with("331")
        || c.starts_with("151")
        || c.starts_with("152")
        || c.starts_with("153")
        || c.starts_with("155")
        || c.starts_with("156")
        || c.starts_with("157")
        || c.starts_with("158")
}

/// Resolves `(debit_vnd, credit_vnd)` for an `OpeningArApItemInput`, converting `foreign_amount * exchange_rate`
/// (rounded to VND) when `debit == 0 && credit == 0 && foreign_amount > 0`.
pub fn resolve_arap_vnd_amounts(
    item: &OpeningArApItemInput,
) -> Result<(Decimal, Decimal), ApiError> {
    if item.exchange_rate <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "opening ar_ap_items exchange_rate must be > 0".into(),
        ));
    }
    if let Some(fc) = item.foreign_amount {
        if fc < Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "opening ar_ap_items foreign_amount must be >= 0".into(),
            ));
        }
        if item.debit == Decimal::ZERO && item.credit == Decimal::ZERO && fc > Decimal::ZERO {
            let vnd = (fc * item.exchange_rate).round_dp(0);
            return match item.partner_type.trim() {
                "CUSTOMER" => Ok((vnd, Decimal::ZERO)),
                "SUPPLIER" => Ok((Decimal::ZERO, vnd)),
                other => Err(ApiError::UnprocessableEntity(format!(
                    "invalid partner_type `{other}` (expected CUSTOMER or SUPPLIER)"
                ))),
            };
        }
    }
    if item.debit < Decimal::ZERO || item.credit < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "opening ar_ap_items debit/credit must be >= 0".into(),
        ));
    }
    if item.debit > Decimal::ZERO && item.credit > Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "opening ar_ap_items cannot have both debit > 0 and credit > 0".into(),
        ));
    }
    Ok((item.debit, item.credit))
}

/// Validates and rolls up non-control GL rows + AR/AP + Inventory opening items into balanced `VoucherLineInput`s.
pub fn build_opening_cutover_lines(
    gl_rows: &[(String, Decimal, Decimal)],
    ar_ap_items: &[OpeningArApItemInput],
    inventory_items: &[OpeningInventoryItemInput],
) -> Result<Vec<VoucherLineInput>, ApiError> {
    let mut rollup: BTreeMap<String, (Decimal, Decimal)> = BTreeMap::new();

    for (code, dr, cr) in gl_rows {
        let acc = code.trim();
        if *dr == Decimal::ZERO && *cr == Decimal::ZERO {
            continue;
        }
        if is_control_opening_account(acc) {
            return Err(ApiError::UnprocessableEntity(format!(
                "CONTROL_ACCOUNT_REQUIRES_SUBLEDGER: account `{acc}` must be entered via ar_ap_items or inventory_items"
            )));
        }
        if *dr < Decimal::ZERO || *cr < Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "opening row amounts must be >= 0".into(),
            ));
        }
        let entry = rollup
            .entry(acc.to_string())
            .or_insert((Decimal::ZERO, Decimal::ZERO));
        entry.0 += *dr;
        entry.1 += *cr;
    }

    for item in ar_ap_items {
        let acc = item.account_code.trim();
        let ptype = item.partner_type.trim();
        match ptype {
            "CUSTOMER" if !acc.starts_with("131") => {
                return Err(ApiError::UnprocessableEntity(format!(
                    "CUSTOMER opening item must use 131* account, got `{acc}`"
                )));
            }
            "SUPPLIER" if !acc.starts_with("331") => {
                return Err(ApiError::UnprocessableEntity(format!(
                    "SUPPLIER opening item must use 331* account, got `{acc}`"
                )));
            }
            "CUSTOMER" | "SUPPLIER" => {}
            _ => {
                return Err(ApiError::UnprocessableEntity(format!(
                    "invalid partner_type `{ptype}` (expected CUSTOMER or SUPPLIER)"
                )));
            }
        }
        let (dr, cr) = resolve_arap_vnd_amounts(item)?;
        if dr == Decimal::ZERO && cr == Decimal::ZERO {
            continue;
        }
        let entry = rollup
            .entry(acc.to_string())
            .or_insert((Decimal::ZERO, Decimal::ZERO));
        entry.0 += dr;
        entry.1 += cr;
    }

    for inv in inventory_items {
        let acc = inv.account_code.trim();
        if !is_control_opening_account(acc) || acc.starts_with("131") || acc.starts_with("331") {
            return Err(ApiError::UnprocessableEntity(format!(
                "inventory opening item must use 151–153/155–158 account, got `{acc}`"
            )));
        }
        if inv.qty_on_hand < Decimal::ZERO || inv.total_value < Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "opening inventory_items qty_on_hand and total_value must be >= 0".into(),
            ));
        }
        if inv.qty_on_hand == Decimal::ZERO && inv.total_value > Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "opening inventory_items with total_value > 0 must have qty_on_hand > 0".into(),
            ));
        }
        if inv.qty_on_hand == Decimal::ZERO && inv.total_value == Decimal::ZERO {
            continue;
        }
        let entry = rollup
            .entry(acc.to_string())
            .or_insert((Decimal::ZERO, Decimal::ZERO));
        entry.0 += inv.total_value;
    }

    let lines: Vec<VoucherLineInput> = rollup
        .into_iter()
        .filter(|(_, (dr, cr))| !(*dr == Decimal::ZERO && *cr == Decimal::ZERO))
        .map(|(account_code, (debit, credit))| VoucherLineInput {
            account_code,
            debit,
            credit,
        })
        .collect();

    validate_voucher_lines(&lines).map_err(|e| ApiError::UnprocessableEntity(e.to_string()))?;
    Ok(lines)
}

/// Computes deterministic SHA-256 hash over GL rows + AR/AP items + Inventory items for idempotency comparison.
pub fn compute_opening_payload_hash(
    posting_date: NaiveDate,
    gl_rows: &[(String, Decimal, Decimal)],
    ar_ap_items: &[OpeningArApItemInput],
    inventory_items: &[OpeningInventoryItemInput],
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(posting_date.to_string().as_bytes());
    hasher.update(b"|GL|");
    for (code, dr, cr) in gl_rows {
        if *dr == Decimal::ZERO && *cr == Decimal::ZERO {
            continue;
        }
        hasher.update(format!("{}:{}:{};", code.trim(), dr.normalize(), cr.normalize()).as_bytes());
    }
    hasher.update(b"|ARAP|");
    for a in ar_ap_items {
        hasher.update(
            format!(
                "{}:{}:{}:{}:{}:{}:{}:{}:{};",
                a.partner_type.trim(),
                a.partner_id,
                a.account_code.trim(),
                a.reference_no.trim(),
                a.currency_code.trim(),
                a.exchange_rate.normalize(),
                a.foreign_amount
                    .map(|f| f.normalize().to_string())
                    .unwrap_or_default(),
                a.debit.normalize(),
                a.credit.normalize()
            )
            .as_bytes(),
        );
    }
    hasher.update(b"|INV|");
    for inv in inventory_items {
        hasher.update(
            format!(
                "{}:{}:{}:{}:{};",
                inv.warehouse_id,
                inv.item_id,
                inv.account_code.trim(),
                inv.qty_on_hand.normalize(),
                inv.total_value.normalize()
            )
            .as_bytes(),
        );
    }
    format!("{:x}", hasher.finalize())
}
