//! Sales Return (`521` / `3331` / `131` + `156` / `632`) at original issue cost (Wave 10.16, UC-07).

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Deserialize;
use sqlx::PgPool;

/// Computed monetary amounts for a sales return.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalesReturnAmounts {
    /// Net revenue deduction (`521`).
    pub net: Decimal,
    /// Output VAT reversal (`3331`).
    pub vat: Decimal,
    /// Total AR credit (`131`).
    pub receivable_credit: Decimal,
    /// Inventory restock / COGS reversal (`156` / `632`) at original issue cost.
    pub cogs_reversal: Decimal,
}

/// Computes exact `Decimal` amounts for a sales return (`round_dp(4)`).
pub fn compute_sales_return(
    qty: Decimal,
    unit_price: Decimal,
    vat_rate: Decimal,
    orig_unit_cost: Decimal,
) -> Result<SalesReturnAmounts, ApiError> {
    if qty <= Decimal::ZERO
        || unit_price <= Decimal::ZERO
        || vat_rate < Decimal::ZERO
        || orig_unit_cost < Decimal::ZERO
    {
        return Err(ApiError::UnprocessableEntity(
            "qty and unit_price must be > 0; vat_rate and orig_unit_cost must be >= 0".to_string(),
        ));
    }
    let net = (qty * unit_price).round_dp(4);
    let vat = (net * vat_rate / Decimal::new(100, 0)).round_dp(4);
    let receivable_credit = net + vat;
    let cogs_reversal = (qty * orig_unit_cost).round_dp(4);
    Ok(SalesReturnAmounts {
        net,
        vat,
        receivable_credit,
        cogs_reversal,
    })
}

/// Request payload for a sales return (`Dr 521 + 3331 / Cr 131`, `Dr 156 / Cr 632`).
#[derive(Debug, Deserialize)]
pub struct SalesReturnRequest {
    /// Customer ID.
    pub customer_id: i64,
    /// Warehouse ID where returned goods are restocked.
    pub warehouse_id: i64,
    /// Item ID.
    pub item_id: i64,
    /// Original `inventory_movements` (`ISSUE`) ID.
    pub original_movement_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Quantity returned (`> 0`).
    pub qty: Decimal,
    /// Unit selling price (`> 0`).
    pub unit_price: Decimal,
    /// Optional output VAT percentage (default `0`).
    pub vat_rate: Option<Decimal>,
    /// Description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
}

/// Posts a sales return atomically: `Dr 521 (+ 3331) / Cr 131`, `Dr Inventory / Cr 632`,
/// restocks `inventory_balances`, inserts `RETURN_IN` movement, decreases customer `ar_ap_ledger`,
/// and writes `SALES_RETURN` audit log.
#[post("/api/v1/trading/sales-returns")]
pub async fn post_sales_return(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<SalesReturnRequest>,
) -> Result<HttpResponse, ApiError> {
    let vat_rate = body.vat_rate.unwrap_or(Decimal::ZERO);
    let preview = compute_sales_return(body.qty, body.unit_price, vat_rate, Decimal::ZERO)?;
    let ret_key = body.idempotency_key.trim();
    if ret_key.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "idempotency_key must not be empty".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // Check idempotency BEFORE locks & policy expiry checks so retries replay 200 OK cleanly.
    if let Some((v_id, v_num, v_date, v_period, v_desc, v_status)) =
        sqlx::query_as::<_, (i64, String, NaiveDate, String, String, String)>(
            "SELECT id, voucher_number, posting_date, period_code, description, status
             FROM vouchers WHERE company_id = $1 AND idempotency_key = $2",
        )
        .bind(&client.company_id)
        .bind(ret_key)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        if v_date != body.posting_date || v_desc != body.description.trim() {
            return Err(ApiError::Conflict(
                "idempotency_key already used with a different payload".to_string(),
            ));
        }
        let existing_131 = sqlx::query_scalar::<_, Decimal>(
            "SELECT COALESCE(SUM(credit), 0) FROM voucher_lines
             WHERE company_id = $1 AND voucher_id = $2 AND account_code = '131'",
        )
        .bind(&client.company_id)
        .bind(v_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if existing_131 != preview.receivable_credit {
            return Err(ApiError::Conflict(
                "idempotency_key already used with a different payload".to_string(),
            ));
        }
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher": {
                "id": v_id,
                "voucher_number": v_num,
                "posting_date": v_date,
                "period_code": v_period,
                "description": v_desc,
                "status": v_status
            },
            "replayed": true
        })));
    }

    crate::firm::policy_params::validate_vat_rate_for_date(
        control_pool.get_ref(),
        vat_rate,
        body.posting_date,
    )
    .await?;

    // Lock order: accounting_periods -> original ISSUE movement -> inventory_balances.
    ensure_open_period(&mut tx, &client.company_id, body.posting_date).await?;

    let orig_row = sqlx::query_as::<_, (i64, Decimal, i64, Option<i64>, Decimal)>(
        "SELECT m.id, m.qty, m.warehouse_id, m.voucher_id, m.unit_cost
         FROM inventory_movements m
         JOIN vouchers v ON v.id = m.voucher_id AND v.company_id = m.company_id
         WHERE m.company_id = $1
           AND m.id = $2
           AND m.item_id = $3
           AND m.movement_type = 'ISSUE'
           AND v.status = 'POSTED'
         FOR UPDATE OF m",
    )
    .bind(&client.company_id)
    .bind(body.original_movement_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (orig_mov_id, orig_qty, orig_wh_id, orig_voucher_id, orig_unit_cost) = orig_row
        .ok_or_else(|| {
            ApiError::NotFound(format!(
                "posted sales ISSUE movement {} not found for item {}",
                body.original_movement_id, body.item_id
            ))
        })?;

    if orig_wh_id != body.warehouse_id {
        return Err(ApiError::UnprocessableEntity(
            "warehouse_id must match original sale warehouse".to_string(),
        ));
    }

    let ov_id = orig_voucher_id.ok_or_else(|| {
        ApiError::UnprocessableEntity("original sale movement has no linked voucher".to_string())
    })?;
    let cust_matches = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(
            SELECT 1 FROM ar_ap_ledger
            WHERE company_id = $1 AND voucher_id = $2
              AND partner_type = 'CUSTOMER' AND partner_id = $3
        )",
    )
    .bind(&client.company_id)
    .bind(ov_id)
    .bind(body.customer_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if !cust_matches {
        return Err(ApiError::UnprocessableEntity(
            "customer_id does not match original sale voucher".to_string(),
        ));
    }

    let already_returned = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(m.qty), 0)
         FROM inventory_movements m
         JOIN vouchers v ON v.id = m.voucher_id AND v.company_id = m.company_id
         WHERE m.company_id = $1
           AND m.original_movement_id = $2
           AND m.movement_type = 'RETURN_IN'
           AND v.status = 'POSTED'",
    )
    .bind(&client.company_id)
    .bind(orig_mov_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if already_returned + body.qty > orig_qty {
        return Err(ApiError::UnprocessableEntity(format!(
            "RETURN_QTY_EXCEEDS_SALE: requested {}, remaining returnable {}",
            body.qty,
            orig_qty - already_returned
        )));
    }

    let gl_inv_acc = sqlx::query_scalar::<_, String>(
        "SELECT gl_inventory_account FROM items WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("item {} not found", body.item_id)))?;

    let regime_code: Option<String> =
        sqlx::query_scalar("SELECT regime_code FROM company_profile WHERE company_id = $1")
            .bind(&client.company_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
    let return_revenue_account = if regime_code.as_deref() == Some("TT133_2016") {
        "5111"
    } else {
        "521"
    };

    let amounts = compute_sales_return(body.qty, body.unit_price, vat_rate, orig_unit_cost)?;

    let mut lines = vec![
        VoucherLineInput {
            account_code: return_revenue_account.to_string(),
            debit: amounts.net,
            credit: Decimal::ZERO,
        },
        VoucherLineInput {
            account_code: "131".to_string(),
            debit: Decimal::ZERO,
            credit: amounts.receivable_credit,
        },
    ];
    if amounts.vat > Decimal::ZERO {
        lines.push(VoucherLineInput {
            account_code: "3331".to_string(),
            debit: amounts.vat,
            credit: Decimal::ZERO,
        });
    }
    if amounts.cogs_reversal > Decimal::ZERO {
        lines.push(VoucherLineInput {
            account_code: gl_inv_acc,
            debit: amounts.cogs_reversal,
            credit: Decimal::ZERO,
        });
        lines.push(VoucherLineInput {
            account_code: "632".to_string(),
            debit: Decimal::ZERO,
            credit: amounts.cogs_reversal,
        });
    }

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        ret_key,
        &lines,
    )
    .await?;

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher": voucher,
            "replayed": true
        })));
    }

    let (new_qty, new_val) = sqlx::query_as::<_, (Decimal, Decimal)>(
        "INSERT INTO inventory_balances (company_id, warehouse_id, item_id, qty_on_hand, total_value)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (company_id, warehouse_id, item_id) DO UPDATE
         SET qty_on_hand = inventory_balances.qty_on_hand + EXCLUDED.qty_on_hand,
             total_value = inventory_balances.total_value + EXCLUDED.total_value
         RETURNING qty_on_hand, total_value",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .bind(body.qty)
    .bind(amounts.cogs_reversal)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref, original_movement_id)
         VALUES ($1, $2, $3, 'RETURN_IN', $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .bind(body.posting_date)
    .bind(body.qty)
    .bind(orig_unit_cost)
    .bind(amounts.cogs_reversal)
    .bind(voucher.id)
    .bind(ret_key)
    .bind(orig_mov_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'CUSTOMER', $2, $3, $4, $5, 'DECREASE')",
    )
    .bind(&client.company_id)
    .bind(body.customer_id)
    .bind(voucher.id)
    .bind(body.posting_date)
    .bind(amounts.receivable_credit)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
         VALUES ($1, $2, 'SALES_RETURN', 'voucher', $3)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "voucher": voucher,
        "qty_on_hand": new_qty,
        "total_value": new_val,
        "cogs_reversed": amounts.cogs_reversal,
        "replayed": false
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sales_return_computes_net_vat_and_cogs_reversal() {
        let res = compute_sales_return(
            Decimal::new(10, 0),
            Decimal::new(20_000, 0),
            Decimal::new(10, 0),
            Decimal::new(11_000, 0),
        )
        .unwrap();
        assert_eq!(res.net, Decimal::new(200_000, 0));
        assert_eq!(res.vat, Decimal::new(20_000, 0));
        assert_eq!(res.receivable_credit, Decimal::new(220_000, 0));
        assert_eq!(res.cogs_reversal, Decimal::new(110_000, 0));
    }

    #[test]
    fn sales_return_rounding_uses_4_decimal_places() {
        let res = compute_sales_return(
            Decimal::new(3, 0),
            Decimal::new(33_333, 4),
            Decimal::ZERO,
            Decimal::new(10_000, 0),
        )
        .unwrap();
        assert_eq!(res.net, Decimal::new(99_999, 4));
    }

    #[test]
    fn sales_return_rejects_invalid_inputs() {
        assert!(
            compute_sales_return(
                Decimal::ZERO,
                Decimal::new(1000, 0),
                Decimal::ZERO,
                Decimal::ZERO
            )
            .is_err()
        );
        assert!(
            compute_sales_return(Decimal::ONE, Decimal::ZERO, Decimal::ZERO, Decimal::ZERO)
                .is_err()
        );
        assert!(
            compute_sales_return(
                Decimal::ONE,
                Decimal::new(1000, 0),
                Decimal::new(-1, 0),
                Decimal::ZERO
            )
            .is_err()
        );
    }
}
