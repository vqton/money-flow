//! Transactional persistence and safe `FULL_REVERSAL` replacement for opening subledgers.

use crate::{
    accounting_core::{
        foundation::ensure_open_period,
        opening_subledger::{
            OpeningArApItemInput, OpeningInventoryItemInput, resolve_arap_vnd_amounts,
        },
        vouchers::{VoucherDto, format_voucher_number},
    },
    error::ApiError,
};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use sqlx::PgConnection;
use std::collections::BTreeMap;

/// Seeds `opening_ar_ap_items`, `ar_ap_ledger`, `opening_inventory_items`, `inventory_balances`,
/// and `inventory_movements` (`OPENING`) inside the posting transaction.
pub async fn persist_opening_subledgers_in_tx(
    tx: &mut PgConnection,
    company_id: &str,
    voucher: &VoucherDto,
    ar_ap_items: &[OpeningArApItemInput],
    inventory_items: &[OpeningInventoryItemInput],
) -> Result<(), ApiError> {
    // Aggregate per (partner_type, partner_id, direction, currency_code, exchange_rate) for `ar_ap_ledger`
    // so multi-item opening entries for the same partner settle cleanly while `opening_ar_ap_items` keeps per-ref detail.
    type ArApLedgerKey = (String, i64, String, String, Decimal);
    let mut arap_ledger_agg: BTreeMap<ArApLedgerKey, (Decimal, Option<Decimal>)> = BTreeMap::new();

    for item in ar_ap_items {
        let ptype = item.partner_type.trim();
        let acc = item.account_code.trim();
        let (dr, cr) = resolve_arap_vnd_amounts(item)?;
        if dr == Decimal::ZERO && cr == Decimal::ZERO {
            continue;
        }
        let table = if ptype == "CUSTOMER" {
            "customers"
        } else {
            "suppliers"
        };
        let exists: bool = sqlx::query_scalar(&format!(
            "SELECT EXISTS(SELECT 1 FROM {table} WHERE company_id = $1 AND id = $2)"
        ))
        .bind(company_id)
        .bind(item.partner_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if !exists {
            return Err(ApiError::UnprocessableEntity(format!(
                "invalid {ptype} partner_id {}",
                item.partner_id
            )));
        }

        sqlx::query(
            "INSERT INTO opening_ar_ap_items
             (company_id, voucher_id, partner_type, partner_id, account_code, reference_no, currency_code, exchange_rate, foreign_amount, debit, credit)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        )
        .bind(company_id)
        .bind(voucher.id)
        .bind(ptype)
        .bind(item.partner_id)
        .bind(acc)
        .bind(item.reference_no.trim())
        .bind(item.currency_code.trim())
        .bind(item.exchange_rate)
        .bind(item.foreign_amount)
        .bind(dr)
        .bind(cr)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let (direction, vnd_amt) = if ptype == "CUSTOMER" {
            if dr > Decimal::ZERO {
                ("INCREASE", dr)
            } else {
                ("DECREASE", cr)
            }
        } else if cr > Decimal::ZERO {
            ("INCREASE", cr)
        } else {
            ("DECREASE", dr)
        };

        let key = (
            ptype.to_string(),
            item.partner_id,
            direction.to_string(),
            item.currency_code.trim().to_string(),
            item.exchange_rate,
        );
        let entry = arap_ledger_agg.entry(key).or_insert((Decimal::ZERO, None));
        entry.0 += vnd_amt;
        if let Some(fc) = item.foreign_amount {
            entry.1 = Some(entry.1.unwrap_or(Decimal::ZERO) + fc);
        }
    }

    for ((ptype, pid, direction, ccy, rate), (vnd_amt, fc_opt)) in arap_ledger_agg {
        sqlx::query(
            "INSERT INTO ar_ap_ledger
             (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction, currency_code, foreign_amount, exchange_rate)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(company_id)
        .bind(&ptype)
        .bind(pid)
        .bind(voucher.id)
        .bind(voucher.posting_date)
        .bind(vnd_amt)
        .bind(&direction)
        .bind(&ccy)
        .bind(fc_opt)
        .bind(rate)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    for inv in inventory_items {
        if inv.qty_on_hand == Decimal::ZERO && inv.total_value == Decimal::ZERO {
            continue;
        }
        let wh_ok: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM warehouses WHERE company_id = $1 AND id = $2)",
        )
        .bind(company_id)
        .bind(inv.warehouse_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        let item_ok: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM items WHERE company_id = $1 AND id = $2)",
        )
        .bind(company_id)
        .bind(inv.item_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if !wh_ok || !item_ok {
            return Err(ApiError::UnprocessableEntity(format!(
                "invalid warehouse_id {} or item_id {}",
                inv.warehouse_id, inv.item_id
            )));
        }

        sqlx::query(
            "INSERT INTO opening_inventory_items
             (company_id, voucher_id, warehouse_id, item_id, account_code, qty_on_hand, total_value)
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(company_id)
        .bind(voucher.id)
        .bind(inv.warehouse_id)
        .bind(inv.item_id)
        .bind(inv.account_code.trim())
        .bind(inv.qty_on_hand)
        .bind(inv.total_value)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        sqlx::query(
            "INSERT INTO inventory_balances (company_id, warehouse_id, item_id, qty_on_hand, total_value)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (company_id, warehouse_id, item_id)
             DO UPDATE SET qty_on_hand = inventory_balances.qty_on_hand + EXCLUDED.qty_on_hand,
                           total_value = inventory_balances.total_value + EXCLUDED.total_value",
        )
        .bind(company_id)
        .bind(inv.warehouse_id)
        .bind(inv.item_id)
        .bind(inv.qty_on_hand)
        .bind(inv.total_value)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let unit_cost = if inv.qty_on_hand > Decimal::ZERO {
            (inv.total_value / inv.qty_on_hand).round_dp(4)
        } else {
            Decimal::ZERO
        };
        sqlx::query(
            "INSERT INTO inventory_movements
             (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref)
             VALUES ($1, $2, $3, 'OPENING', $4, $5, $6, $7, $8, $9)",
        )
        .bind(company_id)
        .bind(inv.warehouse_id)
        .bind(inv.item_id)
        .bind(voucher.posting_date)
        .bind(inv.qty_on_hand)
        .bind(unit_cost)
        .bind(inv.total_value)
        .bind(voucher.id)
        .bind(&voucher.voucher_number)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    Ok(())
}

/// Reverses a prior `OPENING_BALANCES` voucher (`FULL_REVERSAL`) if its period is open and no downstream activity exists.
/// Caller MUST hold `accounting_periods FOR UPDATE` on the target posting date before calling this function.
pub async fn reverse_prior_opening_if_safe_in_tx(
    tx: &mut PgConnection,
    company_id: &str,
    user_id: i64,
    prev_voucher_id: i64,
) -> Result<(), ApiError> {
    let (orig_date, orig_period_code, orig_number): (NaiveDate, String, String) = sqlx::query_as(
        "SELECT posting_date, period_code, voucher_number FROM vouchers WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(prev_voucher_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    ensure_open_period(&mut *tx, company_id, orig_date).await?;

    let has_other_vouchers: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM vouchers
            WHERE company_id = $1
              AND status = 'POSTED'
              AND COALESCE(correction_type, '') <> 'FULL_REVERSAL'
              AND id <> $2
        )",
    )
    .bind(company_id)
    .bind(prev_voucher_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let has_allocations: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM ar_ap_allocations WHERE company_id = $1)")
            .bind(company_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

    let has_live_movements: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM inventory_movements m
            LEFT JOIN vouchers v ON v.id = m.voucher_id AND v.company_id = m.company_id
            WHERE m.company_id = $1
              AND (
                  m.voucher_id IS NULL
                  OR (
                      m.voucher_id <> $2
                      AND v.status = 'POSTED'
                      AND COALESCE(v.correction_type, '') <> 'FULL_REVERSAL'
                  )
              )
        )",
    )
    .bind(company_id)
    .bind(prev_voucher_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if has_other_vouchers || has_allocations || has_live_movements {
        return Err(ApiError::UnprocessableEntity(
            "OPENING_REPLACEMENT_BLOCKED: downstream transactions exist; void or adjust via vouchers".into(),
        ));
    }

    let orig_lines: Vec<(String, Decimal, Decimal)> = sqlx::query_as(
        "SELECT account_code, debit, credit
         FROM voucher_lines
         WHERE company_id = $1 AND voucher_id = $2
         ORDER BY line_no ASC",
    )
    .bind(company_id)
    .bind(prev_voucher_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vouchers WHERE company_id = $1 AND period_code = $2",
    )
    .bind(company_id)
    .bind(&orig_period_code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    let rev_voucher_number = format_voucher_number(orig_date, (count + 1) as u64);
    let rev_description = format!("Đảo số dư đầu kỳ {orig_number}");
    let rev_idem_key = format!("REV-OPENING-{prev_voucher_id}");

    let rev_voucher_id: i64 = sqlx::query_scalar(
        "INSERT INTO vouchers (
             company_id, voucher_number, posting_date, period_code, description,
             status, idempotency_key, created_by, reversal_of_voucher_id, correction_type
         )
         VALUES ($1, $2, $3, $4, $5, 'POSTED', $6, $7, $8, 'FULL_REVERSAL')
         RETURNING id",
    )
    .bind(company_id)
    .bind(&rev_voucher_number)
    .bind(orig_date)
    .bind(&orig_period_code)
    .bind(&rev_description)
    .bind(&rev_idem_key)
    .bind(user_id)
    .bind(prev_voucher_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    for (idx, (account_code, debit, credit)) in orig_lines.iter().enumerate() {
        sqlx::query(
            "INSERT INTO voucher_lines (voucher_id, company_id, line_no, account_code, debit, credit)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(rev_voucher_id)
        .bind(company_id)
        .bind((idx + 1) as i32)
        .bind(account_code)
        .bind(*credit)
        .bind(*debit)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    type PriorArApRow = (
        String,
        i64,
        Decimal,
        String,
        String,
        Option<Decimal>,
        Decimal,
    );
    let prior_arap: Vec<PriorArApRow> = sqlx::query_as(
        "SELECT partner_type, partner_id, amount, direction, currency_code, foreign_amount, exchange_rate
         FROM ar_ap_ledger
         WHERE company_id = $1 AND voucher_id = $2",
    )
    .bind(company_id)
    .bind(prev_voucher_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    for (ptype, pid, amt, dir, ccy, f_amt, rate) in prior_arap {
        let rev_dir = if dir == "INCREASE" {
            "DECREASE"
        } else {
            "INCREASE"
        };
        sqlx::query(
            "INSERT INTO ar_ap_ledger
             (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction, currency_code, foreign_amount, exchange_rate)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(company_id)
        .bind(&ptype)
        .bind(pid)
        .bind(rev_voucher_id)
        .bind(orig_date)
        .bind(amt)
        .bind(rev_dir)
        .bind(&ccy)
        .bind(f_amt)
        .bind(rate)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    let prior_inv: Vec<(i64, i64, Decimal, Decimal)> = sqlx::query_as(
        "SELECT warehouse_id, item_id, qty_on_hand, total_value
         FROM opening_inventory_items
         WHERE company_id = $1 AND voucher_id = $2",
    )
    .bind(company_id)
    .bind(prev_voucher_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    for (wh_id, item_id, qty, val) in prior_inv {
        sqlx::query(
            "UPDATE inventory_balances
             SET qty_on_hand = qty_on_hand - $4,
                 total_value = total_value - $5
             WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3",
        )
        .bind(company_id)
        .bind(wh_id)
        .bind(item_id)
        .bind(qty)
        .bind(val)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        if qty > Decimal::ZERO {
            sqlx::query(
                "INSERT INTO inventory_movements
                 (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref)
                 VALUES ($1, $2, $3, 'ISSUE', $4, $5, 0, $6, $7, $8)",
            )
            .bind(company_id)
            .bind(wh_id)
            .bind(item_id)
            .bind(orig_date)
            .bind(qty)
            .bind(val)
            .bind(rev_voucher_id)
            .bind(&rev_voucher_number)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        }
    }

    sqlx::query(
        "UPDATE vouchers
         SET status = 'REVERSED', voided_by = $3, voided_at = NOW(), void_reason = 'Replaced opening balances'
         WHERE company_id = $1 AND id = $2",
    )
    .bind(company_id)
    .bind(prev_voucher_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(())
}
