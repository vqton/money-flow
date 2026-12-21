//! Trading Operations: warehouses, items, moving weighted-average costing, and inventory-to-GL reconciliation.

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Computes moving weighted-average unit cost after a receipt.
pub fn compute_weighted_average_cost(
    existing_qty: Decimal,
    existing_value: Decimal,
    receipt_qty: Decimal,
    receipt_value: Decimal,
) -> Result<Decimal, ApiError> {
    let total_qty = existing_qty + receipt_qty;
    if total_qty <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "total quantity must be > 0".to_string(),
        ));
    }
    Ok((existing_value + receipt_value) / total_qty)
}

/// Computes issue cost and remaining balance using moving weighted-average, blocking negative stock.
pub fn compute_issue_cost(
    existing_qty: Decimal,
    existing_value: Decimal,
    issue_qty: Decimal,
) -> Result<(Decimal, Decimal, Decimal), ApiError> {
    if issue_qty <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "issue_qty must be > 0".to_string(),
        ));
    }
    if issue_qty > existing_qty {
        return Err(ApiError::UnprocessableEntity(
            "INSUFFICIENT_STOCK".to_string(),
        ));
    }
    let avg_cost = (existing_value / existing_qty).round_dp(4);
    let issue_cost = (avg_cost * issue_qty).round_dp(4);
    let remaining_value = existing_value - issue_cost;
    Ok((avg_cost, issue_cost, remaining_value))
}

/// Warehouse DTO.
#[derive(Debug, Serialize)]
pub struct WarehouseDto {
    /// Internal warehouse ID.
    pub id: i64,
    /// Warehouse code.
    pub code: String,
    /// Warehouse name.
    pub name: String,
}

/// Request payload to create a warehouse.
#[derive(Debug, Deserialize)]
pub struct CreateWarehouseRequest {
    /// Unique warehouse code.
    pub code: String,
    /// Warehouse name.
    pub name: String,
}

/// Creates a warehouse for the active client.
#[post("/api/v1/trading/warehouses")]
pub async fn create_warehouse(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateWarehouseRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim();
    let name = body.name.trim();
    if code.is_empty() || name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "code and name must not be empty".to_string(),
        ));
    }
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO warehouses (company_id, code, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(&client.company_id)
    .bind(code)
    .bind(name)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("warehouse {code} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(WarehouseDto {
        id,
        code: code.to_string(),
        name: name.to_string(),
    }))
}

/// Lists warehouses for the active client.
#[get("/api/v1/trading/warehouses")]
pub async fn list_warehouses(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String)>(
        "SELECT id, code, name FROM warehouses WHERE company_id = $1 ORDER BY code",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<WarehouseDto> = rows
        .into_iter()
        .map(|(id, code, name)| WarehouseDto { id, code, name })
        .collect();
    Ok(HttpResponse::Ok().json(items))
}

/// Item / Product DTO.
#[derive(Debug, Serialize)]
pub struct ItemDto {
    /// Internal item ID.
    pub id: i64,
    /// SKU.
    pub sku: String,
    /// Item name.
    pub name: String,
    /// Unit of measure.
    pub uom: String,
    /// Inventory GL account (default `156`).
    pub gl_inventory_account: String,
}

/// Request payload to create an item.
#[derive(Debug, Deserialize)]
pub struct CreateItemRequest {
    /// Unique SKU.
    pub sku: String,
    /// Item name.
    pub name: String,
    /// Unit of measure.
    pub uom: String,
    /// Inventory GL account (defaults to `156`).
    pub gl_inventory_account: Option<String>,
}

/// Creates an item for the active client.
#[post("/api/v1/trading/items")]
pub async fn create_item(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateItemRequest>,
) -> Result<HttpResponse, ApiError> {
    let sku = body.sku.trim();
    let name = body.name.trim();
    let uom = body.uom.trim();
    if sku.is_empty() || name.is_empty() || uom.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "sku, name, and uom must not be empty".to_string(),
        ));
    }
    let gl_acc = body
        .gl_inventory_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("156");

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO items (company_id, sku, name, uom, gl_inventory_account) VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(&client.company_id)
    .bind(sku)
    .bind(name)
    .bind(uom)
    .bind(gl_acc)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("item {sku} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(ItemDto {
        id,
        sku: sku.to_string(),
        name: name.to_string(),
        uom: uom.to_string(),
        gl_inventory_account: gl_acc.to_string(),
    }))
}

/// Lists items for the active client.
#[get("/api/v1/trading/items")]
pub async fn list_items(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, String, String)>(
        "SELECT id, sku, name, uom, gl_inventory_account FROM items WHERE company_id = $1 ORDER BY sku",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<ItemDto> = rows
        .into_iter()
        .map(|(id, sku, name, uom, gl_inventory_account)| ItemDto {
            id,
            sku,
            name,
            uom,
            gl_inventory_account,
        })
        .collect();
    Ok(HttpResponse::Ok().json(items))
}

/// Request payload for a goods receipt.
#[derive(Debug, Deserialize)]
pub struct GoodsReceiptRequest {
    /// Warehouse ID.
    pub warehouse_id: i64,
    /// Item ID.
    pub item_id: i64,
    /// Movement date.
    pub movement_date: NaiveDate,
    /// Quantity received (`> 0`).
    pub qty: Decimal,
    /// Unit cost (`>= 0`).
    pub unit_cost: Decimal,
}

/// Records a goods receipt and updates moving weighted-average inventory balance.
#[post("/api/v1/trading/receipts")]
pub async fn post_goods_receipt(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<GoodsReceiptRequest>,
) -> Result<HttpResponse, ApiError> {
    if body.qty <= Decimal::ZERO || body.unit_cost < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "qty must be > 0 and unit_cost >= 0".to_string(),
        ));
    }
    let receipt_value = (body.qty * body.unit_cost).round_dp(4);
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    ensure_open_period(&mut tx, &client.company_id, body.movement_date).await?;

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

    let item_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM items WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.item_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if item_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "item {} not found",
            body.item_id
        )));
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
    .bind(receipt_value)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost)
         VALUES ($1, $2, $3, 'RECEIPT', $4, $5, $6, $7)",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .bind(body.movement_date)
    .bind(body.qty)
    .bind(body.unit_cost)
    .bind(receipt_value)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "qty_on_hand": new_qty,
        "total_value": new_val
    })))
}

/// Request payload for a goods issue.
#[derive(Debug, Deserialize)]
pub struct GoodsIssueRequest {
    /// Warehouse ID.
    pub warehouse_id: i64,
    /// Item ID.
    pub item_id: i64,
    /// Movement date.
    pub movement_date: NaiveDate,
    /// Quantity issued (`> 0`).
    pub qty: Decimal,
}

/// Records a goods issue using moving weighted-average cost, blocking negative stock.
#[post("/api/v1/trading/issues")]
pub async fn post_goods_issue(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<GoodsIssueRequest>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    ensure_open_period(&mut tx, &client.company_id, body.movement_date).await?;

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

    let item_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM items WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.item_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if item_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "item {} not found",
            body.item_id
        )));
    }

    let existing = sqlx::query_as::<_, (Decimal, Decimal)>(
        "SELECT qty_on_hand, total_value FROM inventory_balances
         WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (existing_qty, existing_val) = existing.unwrap_or((Decimal::ZERO, Decimal::ZERO));
    let (avg_cost, issue_cost, remaining_val) =
        compute_issue_cost(existing_qty, existing_val, body.qty)?;
    let remaining_qty = existing_qty - body.qty;

    sqlx::query(
        "UPDATE inventory_balances SET qty_on_hand = $1, total_value = $2
         WHERE company_id = $3 AND warehouse_id = $4 AND item_id = $5",
    )
    .bind(remaining_qty)
    .bind(remaining_val)
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost)
         VALUES ($1, $2, $3, 'ISSUE', $4, $5, $6, $7)",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .bind(body.movement_date)
    .bind(body.qty)
    .bind(avg_cost)
    .bind(issue_cost)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "issue_cost": issue_cost,
        "qty_on_hand": remaining_qty,
        "total_value": remaining_val
    })))
}

/// Returns total inventory subledger valuation reconciled against GL inventory control accounts (`156*` / `items.gl_inventory_account`).
#[get("/api/v1/trading/reconciliation")]
pub async fn inventory_reconciliation(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let total_inventory_value = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(total_value), 0) FROM inventory_balances WHERE company_id = $1",
    )
    .bind(&client.company_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let inventory_gl_balance = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1
           AND v.status IN ('POSTED', 'REVERSED')
           AND (
               l.account_code LIKE '156%'
               OR l.account_code IN (SELECT DISTINCT gl_inventory_account FROM items WHERE company_id = $1)
           )",
    )
    .bind(&client.company_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let difference = total_inventory_value - inventory_gl_balance;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "inventory_subledger_value": total_inventory_value,
        "inventory_gl_balance": inventory_gl_balance,
        "difference": difference,
        "is_reconciled": difference == Decimal::ZERO
    })))
}

/// Request payload for an integrated trading purchase (`Dr Inventory + 1331 / Cr 331`).
#[derive(Debug, Deserialize)]
pub struct TradingPurchaseRequest {
    /// Supplier ID.
    pub supplier_id: i64,
    /// Warehouse ID.
    pub warehouse_id: i64,
    /// Item ID.
    pub item_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Quantity purchased (`> 0`).
    pub qty: Decimal,
    /// Unit purchase price (`>= 0`).
    pub unit_cost: Decimal,
    /// Optional freight / landed cost (`>= 0`, allocated to inventory per VAS 02).
    pub freight_cost: Option<Decimal>,
    /// Optional input VAT percentage (e.g., `10` for 10%, default `0`).
    pub vat_rate: Option<Decimal>,
    /// Voucher description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
}

/// Posts a trading purchase atomically: GL voucher (`Dr 156 + 1331 / Cr 331`), inventory balance/movement, AP subledger, and audit log.
#[post("/api/v1/trading/purchases")]
pub async fn post_trading_purchase(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<TradingPurchaseRequest>,
) -> Result<HttpResponse, ApiError> {
    let freight = body.freight_cost.unwrap_or(Decimal::ZERO);
    let vat_rate = body.vat_rate.unwrap_or(Decimal::ZERO);
    if body.qty <= Decimal::ZERO
        || body.unit_cost < Decimal::ZERO
        || freight < Decimal::ZERO
        || vat_rate < Decimal::ZERO
    {
        return Err(ApiError::UnprocessableEntity(
            "qty must be > 0 and unit_cost, freight_cost, vat_rate must be >= 0".to_string(),
        ));
    }

    let inv_value = (body.qty * body.unit_cost).round_dp(4) + freight.round_dp(4);
    let vat_amount = (inv_value * vat_rate / Decimal::new(100, 0)).round_dp(4);
    let total_payable = inv_value + vat_amount;
    if total_payable <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "total purchase value must be > 0".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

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

    let gl_inv_acc = sqlx::query_scalar::<_, String>(
        "SELECT gl_inventory_account FROM items WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("item {} not found", body.item_id)))?;

    let mut lines = vec![VoucherLineInput {
        account_code: gl_inv_acc,
        debit: inv_value,
        credit: Decimal::ZERO,
    }];
    if vat_amount > Decimal::ZERO {
        lines.push(VoucherLineInput {
            account_code: "1331".to_string(),
            debit: vat_amount,
            credit: Decimal::ZERO,
        });
    }
    lines.push(VoucherLineInput {
        account_code: "331".to_string(),
        debit: Decimal::ZERO,
        credit: total_payable,
    });

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        &body.idempotency_key,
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
    .bind(inv_value)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let effective_unit_cost = (inv_value / body.qty).round_dp(4);
    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref)
         VALUES ($1, $2, $3, 'RECEIPT', $4, $5, $6, $7, $8, $9)",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .bind(body.posting_date)
    .bind(body.qty)
    .bind(effective_unit_cost)
    .bind(inv_value)
    .bind(voucher.id)
    .bind(body.idempotency_key.trim())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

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
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'TRADING_PURCHASE', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(serde_json::json!({ "supplier_id": body.supplier_id, "item_id": body.item_id, "qty": body.qty, "total_payable": total_payable }).to_string())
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
        "total_payable": total_payable,
        "replayed": false
    })))
}

/// Request payload for a purchase return at original receipt cost (`Dr 331 / Cr Inventory`, D-01.6).
#[derive(Debug, Deserialize)]
pub struct PurchaseReturnRequest {
    /// Supplier ID.
    pub supplier_id: i64,
    /// Warehouse ID.
    pub warehouse_id: i64,
    /// Item ID.
    pub item_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Quantity returned (`> 0`).
    pub qty: Decimal,
    /// Original receipt unit cost (`> 0`, per D-01.6).
    pub original_unit_cost: Decimal,
    /// Description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
}

/// Posts a purchase return atomically at original receipt cost (`Dr 331 / Cr Inventory`), blocking negative stock.
#[post("/api/v1/trading/purchase-returns")]
pub async fn post_purchase_return(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<PurchaseReturnRequest>,
) -> Result<HttpResponse, ApiError> {
    if body.qty <= Decimal::ZERO || body.original_unit_cost <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "qty and original_unit_cost must be > 0".to_string(),
        ));
    }
    let return_value = (body.qty * body.original_unit_cost).round_dp(4);

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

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

    let gl_inv_acc = sqlx::query_scalar::<_, String>(
        "SELECT gl_inventory_account FROM items WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("item {} not found", body.item_id)))?;

    let existing = sqlx::query_as::<_, (Decimal, Decimal)>(
        "SELECT qty_on_hand, total_value FROM inventory_balances
         WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (existing_qty, existing_val) = existing.unwrap_or((Decimal::ZERO, Decimal::ZERO));
    if body.qty > existing_qty {
        return Err(ApiError::UnprocessableEntity(
            "INSUFFICIENT_STOCK".to_string(),
        ));
    }
    let remaining_qty = existing_qty - body.qty;
    let inv_credit = if remaining_qty == Decimal::ZERO {
        existing_val
    } else {
        return_value.min(existing_val)
    };
    let remaining_val = existing_val - inv_credit;

    let mut lines = vec![
        VoucherLineInput {
            account_code: "331".to_string(),
            debit: return_value,
            credit: Decimal::ZERO,
        },
        VoucherLineInput {
            account_code: gl_inv_acc,
            debit: Decimal::ZERO,
            credit: inv_credit,
        },
    ];
    if inv_credit > return_value {
        lines.push(VoucherLineInput {
            account_code: "632".to_string(),
            debit: inv_credit - return_value,
            credit: Decimal::ZERO,
        });
    } else if return_value > inv_credit {
        lines.push(VoucherLineInput {
            account_code: "632".to_string(),
            debit: Decimal::ZERO,
            credit: return_value - inv_credit,
        });
    }

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        &body.idempotency_key,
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

    sqlx::query(
        "UPDATE inventory_balances SET qty_on_hand = $1, total_value = $2
         WHERE company_id = $3 AND warehouse_id = $4 AND item_id = $5",
    )
    .bind(remaining_qty)
    .bind(remaining_val)
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref)
         VALUES ($1, $2, $3, 'RETURN_OUT', $4, $5, $6, $7, $8, $9)",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .bind(body.posting_date)
    .bind(body.qty)
    .bind(body.original_unit_cost)
    .bind(return_value)
    .bind(voucher.id)
    .bind(body.idempotency_key.trim())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'SUPPLIER', $2, $3, $4, $5, 'DECREASE')",
    )
    .bind(&client.company_id)
    .bind(body.supplier_id)
    .bind(voucher.id)
    .bind(body.posting_date)
    .bind(return_value)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'TRADING_PURCHASE_RETURN', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(serde_json::json!({ "supplier_id": body.supplier_id, "item_id": body.item_id, "qty": body.qty, "return_value": return_value }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "voucher": voucher,
        "qty_on_hand": remaining_qty,
        "total_value": remaining_val,
        "return_value": return_value,
        "replayed": false
    })))
}

/// Request payload for an integrated trading sale (`Dr 131 / Cr 5111 + 3331` and `Dr 632 / Cr Inventory`).
#[derive(Debug, Deserialize)]
pub struct TradingSaleRequest {
    /// Customer ID.
    pub customer_id: i64,
    /// Warehouse ID.
    pub warehouse_id: i64,
    /// Item ID.
    pub item_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Quantity sold (`> 0`).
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

/// Posts a trading sale atomically: GL revenue + VAT + COGS, inventory issue (blocking negative stock), AR subledger, and audit log.
#[post("/api/v1/trading/sales")]
pub async fn post_trading_sale(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<TradingSaleRequest>,
) -> Result<HttpResponse, ApiError> {
    let vat_rate = body.vat_rate.unwrap_or(Decimal::ZERO);
    if body.qty <= Decimal::ZERO || body.unit_price <= Decimal::ZERO || vat_rate < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "qty and unit_price must be > 0 and vat_rate >= 0".to_string(),
        ));
    }

    let revenue = (body.qty * body.unit_price).round_dp(4);
    let vat_amount = (revenue * vat_rate / Decimal::new(100, 0)).round_dp(4);
    let total_receivable = revenue + vat_amount;

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // Check idempotency BEFORE stock lock/subtraction so retries after stock depletion still replay 200 OK.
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
        let existing_131 = sqlx::query_scalar::<_, Decimal>(
            "SELECT COALESCE(SUM(debit), 0) FROM voucher_lines WHERE company_id = $1 AND voucher_id = $2 AND account_code = '131'",
        )
        .bind(&client.company_id)
        .bind(v_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if existing_131 != total_receivable {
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

    let gl_inv_acc = sqlx::query_scalar::<_, String>(
        "SELECT gl_inventory_account FROM items WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("item {} not found", body.item_id)))?;

    let existing = sqlx::query_as::<_, (Decimal, Decimal)>(
        "SELECT qty_on_hand, total_value FROM inventory_balances
         WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (existing_qty, existing_val) = existing.unwrap_or((Decimal::ZERO, Decimal::ZERO));
    let (avg_cost, cogs, remaining_val) = compute_issue_cost(existing_qty, existing_val, body.qty)?;
    let remaining_qty = existing_qty - body.qty;

    let mut lines = vec![
        VoucherLineInput {
            account_code: "131".to_string(),
            debit: total_receivable,
            credit: Decimal::ZERO,
        },
        VoucherLineInput {
            account_code: "5111".to_string(),
            debit: Decimal::ZERO,
            credit: revenue,
        },
    ];
    if vat_amount > Decimal::ZERO {
        lines.push(VoucherLineInput {
            account_code: "3331".to_string(),
            debit: Decimal::ZERO,
            credit: vat_amount,
        });
    }
    if cogs > Decimal::ZERO {
        lines.push(VoucherLineInput {
            account_code: "632".to_string(),
            debit: cogs,
            credit: Decimal::ZERO,
        });
        lines.push(VoucherLineInput {
            account_code: gl_inv_acc,
            debit: Decimal::ZERO,
            credit: cogs,
        });
    }

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        &body.idempotency_key,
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

    sqlx::query(
        "UPDATE inventory_balances SET qty_on_hand = $1, total_value = $2
         WHERE company_id = $3 AND warehouse_id = $4 AND item_id = $5",
    )
    .bind(remaining_qty)
    .bind(remaining_val)
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref)
         VALUES ($1, $2, $3, 'ISSUE', $4, $5, $6, $7, $8, $9)",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .bind(body.posting_date)
    .bind(body.qty)
    .bind(avg_cost)
    .bind(cogs)
    .bind(voucher.id)
    .bind(body.idempotency_key.trim())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'CUSTOMER', $2, $3, $4, $5, 'INCREASE')",
    )
    .bind(&client.company_id)
    .bind(body.customer_id)
    .bind(voucher.id)
    .bind(body.posting_date)
    .bind(total_receivable)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'TRADING_SALE', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(serde_json::json!({ "customer_id": body.customer_id, "item_id": body.item_id, "qty": body.qty, "revenue": revenue, "cogs": cogs }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "voucher": voucher,
        "revenue": revenue,
        "vat_amount": vat_amount,
        "total_receivable": total_receivable,
        "cogs": cogs,
        "qty_on_hand": remaining_qty,
        "total_value": remaining_val,
        "replayed": false
    })))
}

/// Request payload for an inter-warehouse transfer (zero GL impact per D-01.8).
#[derive(Debug, Deserialize)]
pub struct WarehouseTransferRequest {
    /// Source warehouse ID.
    pub from_warehouse_id: i64,
    /// Destination warehouse ID.
    pub to_warehouse_id: i64,
    /// Item ID.
    pub item_id: i64,
    /// Transfer date (`YYYY-MM-DD`).
    pub movement_date: NaiveDate,
    /// Quantity transferred (`> 0`).
    pub qty: Decimal,
}

/// Moves inventory quantity and value between warehouses with zero GL impact (D-01.8).
#[post("/api/v1/trading/transfers")]
pub async fn post_warehouse_transfer(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<WarehouseTransferRequest>,
) -> Result<HttpResponse, ApiError> {
    if body.from_warehouse_id == body.to_warehouse_id || body.qty <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "from_warehouse_id and to_warehouse_id must differ and qty must be > 0".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    ensure_open_period(&mut tx, &client.company_id, body.movement_date).await?;

    let wh_count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM warehouses WHERE company_id = $1 AND id IN ($2, $3)",
    )
    .bind(&client.company_id)
    .bind(body.from_warehouse_id)
    .bind(body.to_warehouse_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if wh_count != 2 {
        return Err(ApiError::NotFound(
            "source or destination warehouse not found".to_string(),
        ));
    }

    let item_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM items WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.item_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if item_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "item {} not found",
            body.item_id
        )));
    }

    // Lock both warehouse rows in ascending warehouse_id order to prevent deadlocks on opposite transfers.
    let (low_wh, high_wh) = if body.from_warehouse_id < body.to_warehouse_id {
        (body.from_warehouse_id, body.to_warehouse_id)
    } else {
        (body.to_warehouse_id, body.from_warehouse_id)
    };
    let _ = sqlx::query(
        "SELECT warehouse_id FROM inventory_balances
         WHERE company_id = $1 AND item_id = $2 AND warehouse_id IN ($3, $4)
         ORDER BY warehouse_id FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(body.item_id)
    .bind(low_wh)
    .bind(high_wh)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let existing = sqlx::query_as::<_, (Decimal, Decimal)>(
        "SELECT qty_on_hand, total_value FROM inventory_balances
         WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(body.from_warehouse_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (existing_qty, existing_val) = existing.unwrap_or((Decimal::ZERO, Decimal::ZERO));
    let (avg_cost, transfer_val, remaining_val) =
        compute_issue_cost(existing_qty, existing_val, body.qty)?;
    let remaining_qty = existing_qty - body.qty;

    sqlx::query(
        "UPDATE inventory_balances SET qty_on_hand = $1, total_value = $2
         WHERE company_id = $3 AND warehouse_id = $4 AND item_id = $5",
    )
    .bind(remaining_qty)
    .bind(remaining_val)
    .bind(&client.company_id)
    .bind(body.from_warehouse_id)
    .bind(body.item_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO inventory_balances (company_id, warehouse_id, item_id, qty_on_hand, total_value)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (company_id, warehouse_id, item_id) DO UPDATE
         SET qty_on_hand = inventory_balances.qty_on_hand + EXCLUDED.qty_on_hand,
             total_value = inventory_balances.total_value + EXCLUDED.total_value",
    )
    .bind(&client.company_id)
    .bind(body.to_warehouse_id)
    .bind(body.item_id)
    .bind(body.qty)
    .bind(transfer_val)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost)
         VALUES ($1, $2, $3, 'TRANSFER_OUT', $4, $5, $6, $7),
                ($1, $8, $3, 'TRANSFER_IN', $4, $5, $6, $7)",
    )
    .bind(&client.company_id)
    .bind(body.from_warehouse_id)
    .bind(body.item_id)
    .bind(body.movement_date)
    .bind(body.qty)
    .bind(avg_cost)
    .bind(transfer_val)
    .bind(body.to_warehouse_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "from_warehouse_id": body.from_warehouse_id,
        "to_warehouse_id": body.to_warehouse_id,
        "qty": body.qty,
        "transfer_value": transfer_val,
        "gl_impact": false
    })))
}

/// Request payload for company-wide periodic weighted-average cost calculation (D-01.1..D-01.4).
#[derive(Debug, Deserialize)]
pub struct RecalculateCostRequest {
    /// A date within the open accounting period to recalculate.
    pub posting_date: NaiveDate,
}

/// Computes company-wide per-item weighted-average unit cost for an open period (blocked in closed periods).
#[post("/api/v1/trading/recalculate-cost")]
pub async fn recalculate_period_cost(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<RecalculateCostRequest>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let period_code = ensure_open_period(&mut tx, &client.company_id, body.posting_date).await?;

    let rows = sqlx::query_as::<_, (i64, String, Decimal, Decimal)>(
        "SELECT i.id, i.sku, COALESCE(SUM(b.qty_on_hand), 0), COALESCE(SUM(b.total_value), 0)
         FROM items i
         LEFT JOIN inventory_balances b
           ON b.company_id = i.company_id AND b.item_id = i.id
         WHERE i.company_id = $1
         GROUP BY i.id, i.sku
         ORDER BY i.sku",
    )
    .bind(&client.company_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|(item_id, sku, total_qty, total_value)| {
            let avg_unit_cost = if total_qty > Decimal::ZERO {
                (total_value / total_qty).round_dp(4)
            } else {
                Decimal::ZERO
            };
            serde_json::json!({
                "item_id": item_id,
                "sku": sku,
                "total_qty": total_qty,
                "total_value": total_value,
                "avg_unit_cost": avg_unit_cost
            })
        })
        .collect();

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "period_code": period_code,
        "items": items
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_average_illustrative_case_matches() {
        // Opening: 100 * 10,000 = 1,000,000
        // Purchase: 100 * 12,000 = 1,200,000
        let avg = compute_weighted_average_cost(
            Decimal::new(100, 0),
            Decimal::new(1_000_000, 0),
            Decimal::new(100, 0),
            Decimal::new(1_200_000, 0),
        )
        .unwrap();
        assert_eq!(avg, Decimal::new(11_000, 0));

        // Issue 150 units -> 1,650,000; remaining 50 units -> 550,000
        let (unit_cost, issue_cost, remaining_val) = compute_issue_cost(
            Decimal::new(200, 0),
            Decimal::new(2_200_000, 0),
            Decimal::new(150, 0),
        )
        .unwrap();
        assert_eq!(unit_cost, Decimal::new(11_000, 0));
        assert_eq!(issue_cost, Decimal::new(1_650_000, 0));
        assert_eq!(remaining_val, Decimal::new(550_000, 0));
    }

    #[test]
    fn negative_stock_is_blocked() {
        let err = compute_issue_cost(
            Decimal::new(10, 0),
            Decimal::new(100_000, 0),
            Decimal::new(11, 0),
        )
        .unwrap_err();
        assert!(matches!(err, ApiError::UnprocessableEntity(_)));
    }
}
