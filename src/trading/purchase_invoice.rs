//! Multi-line Purchase Invoice with proportional VAS 02 freight allocation (Wave 10.16, UC-08).

use crate::{
    accounting_core::{
        VoucherLineInput,
        context::ActiveClient,
        vouchers::{EInvoiceMeta, post_voucher_with_einvoice_in_tx},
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
use std::collections::BTreeMap;

/// Allocates `freight` proportionally across `line_values` (`round_dp(4)`), assigning any rounding
/// remainder to the last line so `sum(allocations) == freight` exactly.
pub fn allocate_freight(
    line_values: &[Decimal],
    freight: Decimal,
) -> Result<Vec<Decimal>, ApiError> {
    if line_values.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "lines must not be empty".to_string(),
        ));
    }
    if freight < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "freight_cost must be >= 0".to_string(),
        ));
    }
    let total_goods: Decimal = line_values.iter().copied().sum();
    if total_goods <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "total goods value must be > 0".to_string(),
        ));
    }
    if freight == Decimal::ZERO {
        return Ok(vec![Decimal::ZERO; line_values.len()]);
    }

    let mut allocs = Vec::with_capacity(line_values.len());
    let mut allocated = Decimal::ZERO;
    let last_idx = line_values.len() - 1;
    for (idx, &val) in line_values.iter().enumerate() {
        if idx == last_idx {
            allocs.push(freight - allocated);
        } else {
            let share = (freight * val / total_goods).round_dp(4);
            allocated += share;
            allocs.push(share);
        }
    }
    Ok(allocs)
}

/// One item line in a multi-line purchase invoice.
#[derive(Debug, Deserialize)]
pub struct PurchaseInvoiceLineRequest {
    /// Item ID.
    pub item_id: i64,
    /// Quantity purchased (`> 0`).
    pub qty: Decimal,
    /// Unit purchase price (`>= 0`).
    pub unit_cost: Decimal,
}

/// Request payload for a multi-line purchase invoice with VAS 02 freight allocation.
#[derive(Debug, Deserialize)]
pub struct PurchaseInvoiceRequest {
    /// Supplier ID.
    pub supplier_id: i64,
    /// Warehouse ID.
    pub warehouse_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Purchase lines (`>= 1`).
    pub lines: Vec<PurchaseInvoiceLineRequest>,
    /// Optional freight / landed cost (`>= 0`, allocated by purchase value).
    pub freight_cost: Option<Decimal>,
    /// Optional input VAT percentage (`>= 0`, default `0`).
    pub vat_rate: Option<Decimal>,
    /// Description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Optional e-invoice serial (`Ký hiệu`).
    #[serde(default)]
    pub invoice_serial: Option<String>,
    /// Optional e-invoice number (`Số hóa đơn`).
    #[serde(default)]
    pub invoice_no: Option<String>,
    /// Optional e-invoice issue date.
    #[serde(default)]
    pub invoice_date: Option<NaiveDate>,
    /// Optional counterparty tax code (`MST`).
    #[serde(default)]
    pub partner_tax_code: Option<String>,
}

/// Posts a multi-line purchase invoice atomically: allocates freight by value,
/// posts 1 GL voucher (`Dr Inventory + 1331 / Cr 331`), updates `inventory_balances`
/// in ascending `item_id` order, inserts `RECEIPT` movements, AP `INCREASE`, and `audit_logs`.
#[post("/api/v1/trading/purchase-invoices")]
pub async fn post_purchase_invoice(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<PurchaseInvoiceRequest>,
) -> Result<HttpResponse, ApiError> {
    if body.lines.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "lines must not be empty".to_string(),
        ));
    }
    let freight = body.freight_cost.unwrap_or(Decimal::ZERO).round_dp(4);
    let vat_rate = body.vat_rate.unwrap_or(Decimal::ZERO);
    if freight < Decimal::ZERO || vat_rate < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "freight_cost and vat_rate must be >= 0".to_string(),
        ));
    }

    let mut line_goods_values = Vec::with_capacity(body.lines.len());
    for l in &body.lines {
        if l.qty <= Decimal::ZERO || l.unit_cost < Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "each line qty must be > 0 and unit_cost >= 0".to_string(),
            ));
        }
        line_goods_values.push((l.qty * l.unit_cost).round_dp(4));
    }

    let freight_allocs = allocate_freight(&line_goods_values, freight)?;
    let total_inv_value: Decimal = line_goods_values.iter().copied().sum::<Decimal>() + freight;
    let vat_amount = (total_inv_value * vat_rate / Decimal::new(100, 0)).round_dp(4);
    let total_payable = total_inv_value + vat_amount;

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let existing_idem: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM vouchers WHERE company_id = $1 AND idempotency_key = $2",
    )
    .bind(&client.company_id)
    .bind(body.idempotency_key.trim())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if existing_idem.is_none() {
        crate::firm::policy_params::validate_vat_rate_for_date(
            control_pool.get_ref(),
            vat_rate,
            body.posting_date,
        )
        .await?;
    }

    let sup_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM suppliers WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.supplier_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if sup_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "supplier {} not found",
            body.supplier_id
        )));
    }

    let wh_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM warehouses WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if wh_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "warehouse {} not found",
            body.warehouse_id
        )));
    }

    // Aggregate inventory debit by gl_inventory_account and keep sorted item order for locking.
    let mut inv_by_account: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut resolved_lines: Vec<(i64, Decimal, Decimal, Decimal)> =
        Vec::with_capacity(body.lines.len());
    for (idx, line) in body.lines.iter().enumerate() {
        let gl_inv_acc = sqlx::query_scalar::<_, String>(
            "SELECT gl_inventory_account FROM items WHERE company_id = $1 AND id = $2",
        )
        .bind(&client.company_id)
        .bind(line.item_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .ok_or_else(|| ApiError::NotFound(format!("item {} not found", line.item_id)))?;

        let landed = line_goods_values[idx] + freight_allocs[idx];
        *inv_by_account.entry(gl_inv_acc).or_insert(Decimal::ZERO) += landed;
        resolved_lines.push((line.item_id, line.qty, landed, freight_allocs[idx]));
    }

    let mut voucher_lines: Vec<VoucherLineInput> = inv_by_account
        .into_iter()
        .map(|(acc, amt)| VoucherLineInput {
            account_code: acc,
            debit: amt,
            credit: Decimal::ZERO,
        })
        .collect();
    if vat_amount > Decimal::ZERO {
        voucher_lines.push(VoucherLineInput {
            account_code: "1331".to_string(),
            debit: vat_amount,
            credit: Decimal::ZERO,
        });
    }
    voucher_lines.push(VoucherLineInput {
        account_code: "331".to_string(),
        debit: Decimal::ZERO,
        credit: total_payable,
    });

    let einvoice = EInvoiceMeta {
        invoice_serial: body.invoice_serial.clone(),
        invoice_no: body.invoice_no.clone(),
        invoice_date: body.invoice_date,
        partner_tax_code: body.partner_tax_code.clone(),
    };
    let (voucher, created) = post_voucher_with_einvoice_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        &body.idempotency_key,
        &voucher_lines,
        Some(&einvoice),
    )
    .await?;

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher": voucher,
            "replayed": true
        })));
    }

    // Upsert inventory_balances in ascending item_id order to prevent deadlocks.
    let mut sorted_for_balance: Vec<(i64, Decimal, Decimal)> = resolved_lines
        .iter()
        .map(|&(item_id, qty, landed, _)| (item_id, qty, landed))
        .collect();
    sorted_for_balance.sort_by_key(|(item_id, _, _)| *item_id);

    for (item_id, qty, landed) in sorted_for_balance {
        sqlx::query(
            "INSERT INTO inventory_balances (company_id, warehouse_id, item_id, qty_on_hand, total_value)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (company_id, warehouse_id, item_id) DO UPDATE
             SET qty_on_hand = inventory_balances.qty_on_hand + EXCLUDED.qty_on_hand,
                 total_value = inventory_balances.total_value + EXCLUDED.total_value",
        )
        .bind(&client.company_id)
        .bind(body.warehouse_id)
        .bind(item_id)
        .bind(qty)
        .bind(landed)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    let base_key = body.idempotency_key.trim();
    for (idx, (item_id, qty, landed, _)) in resolved_lines.iter().enumerate() {
        let eff_unit_cost = (*landed / *qty).round_dp(4);
        let src_ref = if idx == 0 {
            base_key.to_string()
        } else {
            format!("{base_key}#{}", idx + 1)
        };
        sqlx::query(
            "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref)
             VALUES ($1, $2, $3, 'RECEIPT', $4, $5, $6, $7, $8, $9)",
        )
        .bind(&client.company_id)
        .bind(body.warehouse_id)
        .bind(item_id)
        .bind(body.posting_date)
        .bind(qty)
        .bind(eff_unit_cost)
        .bind(landed)
        .bind(voucher.id)
        .bind(&src_ref)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'SUPPLIER', $2, $3, $4, $5, 'INCREASE')",
    )
    .bind(&client.company_id)
    .bind(body.supplier_id)
    .bind(voucher.id)
    .bind(body.posting_date)
    .bind(total_payable)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
         VALUES ($1, $2, 'PURCHASE_INVOICE', 'voucher', $3)",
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
        "total_inventory_value": total_inv_value,
        "vat_amount": vat_amount,
        "total_payable": total_payable,
        "freight_allocations": freight_allocs,
        "replayed": false
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocate_freight_splits_proportionally_with_exact_remainder() {
        let a1 = allocate_freight(
            &[Decimal::new(1_000_000, 0), Decimal::new(2_000_000, 0)],
            Decimal::new(300_000, 0),
        )
        .unwrap();
        assert_eq!(a1, vec![Decimal::new(100_000, 0), Decimal::new(200_000, 0)]);

        let a2 = allocate_freight(
            &[Decimal::ONE, Decimal::ONE, Decimal::ONE],
            Decimal::new(100, 0),
        )
        .unwrap();
        assert_eq!(
            a2,
            vec![
                Decimal::new(333_333, 4),
                Decimal::new(333_333, 4),
                Decimal::new(333_334, 4),
            ]
        );
        assert_eq!(a2.iter().copied().sum::<Decimal>(), Decimal::new(100, 0));
    }

    #[test]
    fn allocate_freight_conserves_total_across_200_cases() {
        for i in 1..=200_i64 {
            let lines = vec![
                Decimal::new(i * 137 + 11, 2),
                Decimal::new(i * 293 + 7, 2),
                Decimal::new(i * 509 + 3, 2),
            ];
            let freight = Decimal::new(i * 97, 2);
            let allocs = allocate_freight(&lines, freight).unwrap();
            assert_eq!(allocs.iter().copied().sum::<Decimal>(), freight);
        }
    }

    #[test]
    fn allocate_freight_rejects_invalid_inputs() {
        assert!(allocate_freight(&[], Decimal::TEN).is_err());
        assert!(allocate_freight(&[Decimal::TEN], Decimal::new(-1, 0)).is_err());
        assert!(allocate_freight(&[Decimal::ZERO], Decimal::TEN).is_err());
        assert_eq!(
            allocate_freight(&[Decimal::TEN, Decimal::TEN], Decimal::ZERO).unwrap(),
            vec![Decimal::ZERO, Decimal::ZERO]
        );
    }
}
