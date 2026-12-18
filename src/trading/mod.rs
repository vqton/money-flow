//! Trading Operations: warehouses, items, moving weighted-average costing, and inventory-to-GL reconciliation.

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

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
    control_pool: web::Data<MySqlPool>,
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
    let res = sqlx::query("INSERT INTO warehouses (company_id, code, name) VALUES (?, ?, ?)")
        .bind(&client.company_id)
        .bind(code)
        .bind(name)
        .execute(&client.pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("1062") => {
                ApiError::UnprocessableEntity(format!("warehouse {code} already exists"))
            }
            _ => ApiError::Internal(e.to_string()),
        })?;

    Ok(HttpResponse::Created().json(WarehouseDto {
        id: res.last_insert_id() as i64,
        code: code.to_string(),
        name: name.to_string(),
    }))
}

/// Lists warehouses for the active client.
#[get("/api/v1/trading/warehouses")]
pub async fn list_warehouses(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String)>(
        "SELECT id, code, name FROM warehouses WHERE company_id = ? ORDER BY code",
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
    control_pool: web::Data<MySqlPool>,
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
    let res = sqlx::query(
        "INSERT INTO items (company_id, sku, name, uom, gl_inventory_account) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&client.company_id)
    .bind(sku)
    .bind(name)
    .bind(uom)
    .bind(gl_acc)
    .execute(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("1062") => {
            ApiError::UnprocessableEntity(format!("item {sku} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(ItemDto {
        id: res.last_insert_id() as i64,
        sku: sku.to_string(),
        name: name.to_string(),
        uom: uom.to_string(),
        gl_inventory_account: gl_acc.to_string(),
    }))
}

/// Lists items for the active client.
#[get("/api/v1/trading/items")]
pub async fn list_items(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, String, String)>(
        "SELECT id, sku, name, uom, gl_inventory_account FROM items WHERE company_id = ? ORDER BY sku",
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
    control_pool: web::Data<MySqlPool>,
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

    let wh_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM warehouses WHERE company_id = ? AND id = ?",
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

    let item_exists =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM items WHERE company_id = ? AND id = ?")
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
         WHERE company_id = ? AND warehouse_id = ? AND item_id = ? FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (existing_qty, existing_val) = existing.unwrap_or((Decimal::ZERO, Decimal::ZERO));
    let new_qty = existing_qty + body.qty;
    let new_val = existing_val + receipt_value;

    sqlx::query(
        "INSERT INTO inventory_balances (company_id, warehouse_id, item_id, qty_on_hand, total_value)
         VALUES (?, ?, ?, ?, ?)
         ON DUPLICATE KEY UPDATE qty_on_hand = VALUES(qty_on_hand), total_value = VALUES(total_value)",
    )
    .bind(&client.company_id)
    .bind(body.warehouse_id)
    .bind(body.item_id)
    .bind(new_qty)
    .bind(new_val)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost)
         VALUES (?, ?, ?, 'RECEIPT', ?, ?, ?, ?)",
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
    control_pool: web::Data<MySqlPool>,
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

    let wh_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM warehouses WHERE company_id = ? AND id = ?",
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

    let item_exists =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM items WHERE company_id = ? AND id = ?")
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
         WHERE company_id = ? AND warehouse_id = ? AND item_id = ? FOR UPDATE",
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
        "UPDATE inventory_balances SET qty_on_hand = ?, total_value = ?
         WHERE company_id = ? AND warehouse_id = ? AND item_id = ?",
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
         VALUES (?, ?, ?, 'ISSUE', ?, ?, ?, ?)",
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

/// Returns total inventory subledger valuation for reconciliation against GL `156`.
#[get("/api/v1/trading/reconciliation")]
pub async fn inventory_reconciliation(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let total_inventory_value = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(total_value), 0) FROM inventory_balances WHERE company_id = ?",
    )
    .bind(&client.company_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "inventory_subledger_value": total_inventory_value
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
