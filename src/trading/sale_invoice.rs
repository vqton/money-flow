//! Multi-line Sales Invoice with inventory issue, moving-average COGS (`632/156`),
//! credit (`131` + `ar_ap_ledger`) or immediate cash/bank (`1111`/`1121`) collection.

use crate::{
    accounting_core::{
        VoucherLineInput,
        context::ActiveClient,
        foundation::ensure_open_period,
        vouchers::{EInvoiceMeta, VoucherDto, post_voucher_with_einvoice_in_tx},
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
    trading::{
        compute_issue_cost,
        service_purchases::{ServicePaymentMode, compute_service_line_vat},
    },
};
use actix_web::{HttpResponse, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::BTreeMap;

/// A single item line on a multi-line sales invoice.
#[derive(Debug, Clone, Deserialize)]
pub struct SaleInvoiceLineInput {
    /// Item ID (`items.id`).
    pub item_id: i64,
    /// Quantity sold (`> 0`).
    pub qty: Decimal,
    /// Unit selling price (`>= 0`).
    pub unit_price: Decimal,
    /// Optional revenue account code (defaults to `"5111"`).
    #[serde(default)]
    pub revenue_account_code: Option<String>,
    /// Optional VAT rate percentage (`0`, `5`, `8`, `10`, or `None` for KCT).
    #[serde(default)]
    pub vat_rate: Option<Decimal>,
    /// Optional exact VAT amount override (`>= 0`).
    #[serde(default)]
    pub vat_amount: Option<Decimal>,
    /// Optional output VAT account code (defaults to `"3331"`).
    #[serde(default)]
    pub vat_account_code: Option<String>,
}

/// Request payload for `POST /api/v1/trading/sale-invoices`.
#[derive(Debug, Deserialize)]
pub struct SaleInvoiceRequest {
    /// Customer ID (`customers.id`).
    pub customer_id: i64,
    /// Warehouse ID (`warehouses.id`).
    pub warehouse_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Collection mode (`CREDIT`, `CASH`, `BANK`). Defaults to `CREDIT`.
    #[serde(default)]
    pub payment_mode: ServicePaymentMode,
    /// Optional cash/bank account override for `CASH` (`111*`) or `BANK` (`112*`).
    #[serde(default)]
    pub cash_account_code: Option<String>,
    /// Optional AR account override for `CREDIT` (defaults to `"131"`).
    #[serde(default)]
    pub debit_account_code: Option<String>,
    /// Optional collection due date for credit invoices.
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    /// Voucher description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Item lines (`>= 1`).
    pub lines: Vec<SaleInvoiceLineInput>,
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

/// Response payload for `POST /api/v1/trading/sale-invoices`.
#[derive(Debug, Serialize)]
pub struct SaleInvoiceResponse {
    /// Posted or replayed GL voucher.
    pub voucher: VoucherDto,
    /// Applied collection mode.
    pub payment_mode: ServicePaymentMode,
    /// Pre-tax revenue subtotal.
    pub subtotal: Decimal,
    /// Total output VAT.
    pub vat_total: Decimal,
    /// Total receivable / collected (`subtotal + vat_total`).
    pub grand_total: Decimal,
    /// Total COGS recognized (`Dr 632 / Cr 156`).
    pub total_cogs: Decimal,
    /// Open AR amount added (`grand_total` for `CREDIT`, `0` for `CASH`/`BANK`).
    pub ar_open_amount: Decimal,
    /// True when replayed via idempotency key.
    pub replayed: bool,
}

/// Pre-validated revenue & VAT breakdown before inventory COGS resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltSaleInvoiceHeader {
    /// Debit account (`131*`, `111*`, or `112*`).
    pub debit_account_code: String,
    /// Revenue credit totals grouped by account code.
    pub credit_by_account: BTreeMap<String, Decimal>,
    /// Output VAT credit totals grouped by account code.
    pub vat_by_account: BTreeMap<String, Decimal>,
    /// Pre-tax revenue subtotal.
    pub subtotal: Decimal,
    /// Total output VAT.
    pub vat_total: Decimal,
    /// Grand total (`subtotal + vat_total`).
    pub grand_total: Decimal,
    /// Distinct non-zero VAT rates used.
    pub vat_rates: Vec<Decimal>,
    /// Aggregated qty requested per `item_id` (ascending key order for deadlock-free locking).
    pub qty_by_item: BTreeMap<i64, Decimal>,
}

/// Validates sales invoice lines and builds revenue/VAT totals and sorted `qty_by_item`.
pub fn build_sale_invoice_header(
    req: &SaleInvoiceRequest,
) -> Result<BuiltSaleInvoiceHeader, ApiError> {
    if req.description.trim().is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "description must not be empty".to_string(),
        ));
    }
    if req.idempotency_key.trim().is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "idempotency_key must not be empty".to_string(),
        ));
    }
    if req.lines.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "lines must not be empty".to_string(),
        ));
    }

    let debit_account_code = match req.payment_mode {
        ServicePaymentMode::Credit => {
            let acc = req
                .debit_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("131");
            if !acc.starts_with("131") {
                return Err(ApiError::UnprocessableEntity(
                    "debit_account_code must be a 131* receivable account in CREDIT mode"
                        .to_string(),
                ));
            }
            acc.to_string()
        }
        ServicePaymentMode::Cash => {
            let acc = req
                .cash_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("1111");
            if !acc.starts_with("111") {
                return Err(ApiError::UnprocessableEntity(
                    "cash_account_code must be a 111* cash account in CASH mode".to_string(),
                ));
            }
            acc.to_string()
        }
        ServicePaymentMode::Bank => {
            let acc = req
                .cash_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("1121");
            if !acc.starts_with("112") {
                return Err(ApiError::UnprocessableEntity(
                    "cash_account_code must be a 112* bank account in BANK mode".to_string(),
                ));
            }
            acc.to_string()
        }
    };

    let mut credit_by_account: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut vat_by_account: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut qty_by_item: BTreeMap<i64, Decimal> = BTreeMap::new();
    let mut vat_rates: Vec<Decimal> = Vec::new();
    let mut subtotal = Decimal::ZERO;
    let mut vat_total = Decimal::ZERO;

    for line in &req.lines {
        if line.qty <= Decimal::ZERO || line.unit_price < Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "each line qty must be > 0 and unit_price >= 0".to_string(),
            ));
        }
        let line_rev = (line.qty * line.unit_price).round_dp(4);
        if line_rev <= Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "each line revenue (qty * unit_price) must be > 0".to_string(),
            ));
        }
        let line_vat = compute_service_line_vat(line_rev, line.vat_rate, line.vat_amount)?;
        if let Some(rate) = line.vat_rate
            && rate > Decimal::ZERO
            && !vat_rates.contains(&rate)
        {
            vat_rates.push(rate);
        }

        let rev_acc = line
            .revenue_account_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("5111")
            .to_string();
        *credit_by_account.entry(rev_acc).or_insert(Decimal::ZERO) += line_rev;

        if line_vat > Decimal::ZERO {
            let vat_acc = line
                .vat_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("3331")
                .to_string();
            *vat_by_account.entry(vat_acc).or_insert(Decimal::ZERO) += line_vat;
        }

        *qty_by_item.entry(line.item_id).or_insert(Decimal::ZERO) += line.qty;
        subtotal += line_rev;
        vat_total += line_vat;
    }

    Ok(BuiltSaleInvoiceHeader {
        debit_account_code,
        credit_by_account,
        vat_by_account,
        subtotal,
        vat_total,
        grand_total: subtotal + vat_total,
        vat_rates,
        qty_by_item,
    })
}

/// Posts a multi-line sales invoice atomically: checks idempotency before period/stock locks,
/// locks `accounting_periods` then `inventory_balances` in ascending `item_id` order, posts GL
/// (`Dr 131/1111/1121 / Cr 5111 + 3331`, `Dr 632 / Cr 156`), deducts stock, inserts `ISSUE`
/// movements, `ar_ap_ledger` (`CUSTOMER`, `INCREASE` on `CREDIT`), and `audit_logs`.
#[post("/api/v1/trading/sale-invoices")]
pub async fn post_sale_invoice(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<SaleInvoiceRequest>,
) -> Result<HttpResponse, ApiError> {
    let built = build_sale_invoice_header(&body)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let sale_key = body.idempotency_key.trim();
    if let Some((v_id, v_num, v_date, v_period, v_desc, v_status)) =
        sqlx::query_as::<_, (i64, String, NaiveDate, String, String, String)>(
            "SELECT id, voucher_number, posting_date, period_code, description, status
             FROM vouchers WHERE company_id = $1 AND idempotency_key = $2",
        )
        .bind(&client.company_id)
        .bind(sale_key)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        if v_date != body.posting_date || v_desc != body.description.trim() {
            return Err(ApiError::Conflict(
                "idempotency_key already used with a different payload".to_string(),
            ));
        }
        let existing_debit = sqlx::query_scalar::<_, Decimal>(
            "SELECT COALESCE(SUM(debit), 0) FROM voucher_lines
             WHERE company_id = $1 AND voucher_id = $2 AND account_code = $3",
        )
        .bind(&client.company_id)
        .bind(v_id)
        .bind(&built.debit_account_code)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if existing_debit != built.grand_total {
            return Err(ApiError::Conflict(
                "idempotency_key already used with a different payload".to_string(),
            ));
        }
        let existing_wh = sqlx::query_scalar::<_, Option<i64>>(
            "SELECT MIN(warehouse_id) FROM inventory_movements
             WHERE company_id = $1 AND voucher_id = $2",
        )
        .bind(&client.company_id)
        .bind(v_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if existing_wh != Some(body.warehouse_id) {
            return Err(ApiError::Conflict(
                "idempotency_key already used with a different warehouse_id".to_string(),
            ));
        }
        let existing_cogs = sqlx::query_scalar::<_, Decimal>(
            "SELECT COALESCE(SUM(debit), 0) FROM voucher_lines
             WHERE company_id = $1 AND voucher_id = $2 AND account_code = '632'",
        )
        .bind(&client.company_id)
        .bind(v_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        let _ = tx.rollback().await;
        let ar_open_amount = if body.payment_mode == ServicePaymentMode::Credit {
            built.grand_total
        } else {
            Decimal::ZERO
        };
        return Ok(HttpResponse::Ok().json(SaleInvoiceResponse {
            voucher: VoucherDto {
                id: v_id,
                voucher_number: v_num,
                posting_date: v_date,
                period_code: v_period,
                description: v_desc,
                status: v_status,
            },
            payment_mode: body.payment_mode,
            subtotal: built.subtotal,
            vat_total: built.vat_total,
            grand_total: built.grand_total,
            total_cogs: existing_cogs,
            ar_open_amount,
            replayed: true,
        }));
    }

    for &rate in &built.vat_rates {
        crate::firm::policy_params::validate_vat_rate_for_date(
            control_pool.get_ref(),
            rate,
            body.posting_date,
        )
        .await?;
    }

    ensure_open_period(&mut tx, &client.company_id, body.posting_date).await?;

    let cust_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM customers WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.customer_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if cust_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "customer {} not found",
            body.customer_id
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

    // Lock inventory_balances in ascending item_id order to prevent concurrent deadlocks.
    struct ItemIssueState {
        gl_inv_acc: String,
        avg_cost: Decimal,
        remaining_qty: Decimal,
        remaining_val: Decimal,
    }
    let mut item_states: BTreeMap<i64, ItemIssueState> = BTreeMap::new();
    let mut cogs_by_inv_acc: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut total_cogs = Decimal::ZERO;

    for (&item_id, &total_qty) in &built.qty_by_item {
        let gl_inv_acc = sqlx::query_scalar::<_, String>(
            "SELECT gl_inventory_account FROM items WHERE company_id = $1 AND id = $2",
        )
        .bind(&client.company_id)
        .bind(item_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .ok_or_else(|| ApiError::NotFound(format!("item {item_id} not found")))?;

        let existing = sqlx::query_as::<_, (Decimal, Decimal)>(
            "SELECT qty_on_hand, total_value FROM inventory_balances
             WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3 FOR UPDATE",
        )
        .bind(&client.company_id)
        .bind(body.warehouse_id)
        .bind(item_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let (existing_qty, existing_val) = existing.unwrap_or((Decimal::ZERO, Decimal::ZERO));
        let (avg_cost, item_cogs, remaining_val) =
            compute_issue_cost(existing_qty, existing_val, total_qty)?;
        let remaining_qty = existing_qty - total_qty;

        if item_cogs > Decimal::ZERO {
            *cogs_by_inv_acc
                .entry(gl_inv_acc.clone())
                .or_insert(Decimal::ZERO) += item_cogs;
            total_cogs += item_cogs;
        }

        item_states.insert(
            item_id,
            ItemIssueState {
                gl_inv_acc,
                avg_cost,
                remaining_qty,
                remaining_val,
            },
        );
    }

    let mut voucher_lines = vec![VoucherLineInput {
        account_code: built.debit_account_code.clone(),
        debit: built.grand_total,
        credit: Decimal::ZERO,
    }];
    for (account_code, credit) in &built.credit_by_account {
        voucher_lines.push(VoucherLineInput {
            account_code: account_code.clone(),
            debit: Decimal::ZERO,
            credit: *credit,
        });
    }
    for (account_code, credit) in &built.vat_by_account {
        voucher_lines.push(VoucherLineInput {
            account_code: account_code.clone(),
            debit: Decimal::ZERO,
            credit: *credit,
        });
    }
    if total_cogs > Decimal::ZERO {
        voucher_lines.push(VoucherLineInput {
            account_code: "632".to_string(),
            debit: total_cogs,
            credit: Decimal::ZERO,
        });
        for (gl_inv_acc, inv_cogs) in &cogs_by_inv_acc {
            voucher_lines.push(VoucherLineInput {
                account_code: gl_inv_acc.clone(),
                debit: Decimal::ZERO,
                credit: *inv_cogs,
            });
        }
    }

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

    let ar_open_amount = if body.payment_mode == ServicePaymentMode::Credit {
        built.grand_total
    } else {
        Decimal::ZERO
    };

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(SaleInvoiceResponse {
            voucher,
            payment_mode: body.payment_mode,
            subtotal: built.subtotal,
            vat_total: built.vat_total,
            grand_total: built.grand_total,
            total_cogs,
            ar_open_amount,
            replayed: true,
        }));
    }

    for (&item_id, st) in &item_states {
        sqlx::query(
            "UPDATE inventory_balances SET qty_on_hand = $1, total_value = $2
             WHERE company_id = $3 AND warehouse_id = $4 AND item_id = $5",
        )
        .bind(st.remaining_qty)
        .bind(st.remaining_val)
        .bind(&client.company_id)
        .bind(body.warehouse_id)
        .bind(item_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    for line in &body.lines {
        let st = item_states.get(&line.item_id).ok_or_else(|| {
            ApiError::Internal(format!("missing locked state for item {}", line.item_id))
        })?;
        let line_cogs = (line.qty * st.avg_cost).round_dp(4);
        let _ = &st.gl_inv_acc;
        sqlx::query(
            "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref)
             VALUES ($1, $2, $3, 'ISSUE', $4, $5, $6, $7, $8, $9)",
        )
        .bind(&client.company_id)
        .bind(body.warehouse_id)
        .bind(line.item_id)
        .bind(body.posting_date)
        .bind(line.qty)
        .bind(st.avg_cost)
        .bind(line_cogs)
        .bind(voucher.id)
        .bind(sale_key)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    if body.payment_mode == ServicePaymentMode::Credit {
        sqlx::query(
            "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
             VALUES ($1, 'CUSTOMER', $2, $3, $4, $5, 'INCREASE')",
        )
        .bind(&client.company_id)
        .bind(body.customer_id)
        .bind(voucher.id)
        .bind(body.posting_date)
        .bind(built.grand_total)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'TRADING_SALE_INVOICE', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(
        serde_json::json!({
            "customer_id": body.customer_id,
            "warehouse_id": body.warehouse_id,
            "payment_mode": body.payment_mode,
            "due_date": body.due_date,
            "line_count": body.lines.len(),
            "subtotal": built.subtotal,
            "vat_total": built.vat_total,
            "grand_total": built.grand_total,
            "total_cogs": total_cogs,
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(SaleInvoiceResponse {
        voucher,
        payment_mode: body.payment_mode,
        subtotal: built.subtotal,
        vat_total: built.vat_total,
        grand_total: built.grand_total,
        total_cogs,
        ar_open_amount,
        replayed: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_req(mode: ServicePaymentMode) -> SaleInvoiceRequest {
        SaleInvoiceRequest {
            customer_id: 1,
            warehouse_id: 1,
            posting_date: NaiveDate::from_ymd_opt(2026, 12, 30).expect("valid date"),
            payment_mode: mode,
            cash_account_code: None,
            debit_account_code: None,
            due_date: None,
            description: "Bán hàng đa dòng T12".to_string(),
            idempotency_key: "sinv-test-1".to_string(),
            lines: vec![
                SaleInvoiceLineInput {
                    item_id: 20,
                    qty: Decimal::new(2, 0),
                    unit_price: Decimal::new(15_000_000, 0),
                    revenue_account_code: None,
                    vat_rate: Some(Decimal::new(10, 0)),
                    vat_amount: None,
                    vat_account_code: None,
                },
                SaleInvoiceLineInput {
                    item_id: 10,
                    qty: Decimal::new(5, 0),
                    unit_price: Decimal::new(300_000, 0),
                    revenue_account_code: Some("5112".to_string()),
                    vat_rate: Some(Decimal::new(8, 0)),
                    vat_amount: None,
                    vat_account_code: None,
                },
            ],
            invoice_serial: None,
            invoice_no: None,
            invoice_date: None,
            partner_tax_code: None,
        }
    }

    #[test]
    fn builds_multiline_sale_header_and_sorts_items() {
        let built = build_sale_invoice_header(&sample_req(ServicePaymentMode::Credit))
            .expect("valid build");
        assert_eq!(built.debit_account_code, "131");
        assert_eq!(built.subtotal, Decimal::new(31_500_000, 0));
        assert_eq!(built.vat_total, Decimal::new(3_120_000, 0));
        assert_eq!(built.grand_total, Decimal::new(34_620_000, 0));
        let keys: Vec<i64> = built.qty_by_item.keys().copied().collect();
        assert_eq!(keys, vec![10, 20]);
    }

    #[test]
    fn enforces_cash_bank_and_credit_account_prefixes() {
        let cash = build_sale_invoice_header(&sample_req(ServicePaymentMode::Cash)).expect("cash");
        assert_eq!(cash.debit_account_code, "1111");

        let mut bad_credit = sample_req(ServicePaymentMode::Credit);
        bad_credit.debit_account_code = Some("1111".to_string());
        assert!(build_sale_invoice_header(&bad_credit).is_err());

        let mut empty_lines = sample_req(ServicePaymentMode::Credit);
        empty_lines.lines.clear();
        assert!(build_sale_invoice_header(&empty_lines).is_err());
    }
}
