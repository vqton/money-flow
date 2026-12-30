//! Inventory Balance Query & Multi-line Warehouse Vouchers (`RECEIPT`, `ISSUE`, `TRANSFER`).

use crate::{
    accounting_core::{
        VoucherLineInput,
        context::ActiveClient,
        foundation::ensure_open_period,
        vouchers::{VoucherDto, post_voucher_in_tx},
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
    trading::compute_issue_cost,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::BTreeMap;

/// Live stock-on-hand balance per warehouse and item.
#[derive(Debug, Serialize)]
pub struct InventoryBalanceDto {
    /// Warehouse ID.
    pub warehouse_id: i64,
    /// Warehouse code.
    pub warehouse_code: String,
    /// Warehouse name.
    pub warehouse_name: String,
    /// Item ID.
    pub item_id: i64,
    /// Item SKU.
    pub item_sku: String,
    /// Item name.
    pub item_name: String,
    /// Unit of measure.
    pub uom: String,
    /// Quantity on hand.
    pub qty_on_hand: Decimal,
    /// Moving-average unit cost (`total_value / qty_on_hand`, `0` when `qty_on_hand <= 0`).
    pub avg_unit_cost: Decimal,
    /// Total inventory value.
    pub total_value: Decimal,
}

/// Optional filter for `GET /api/v1/trading/inventory-balances`.
#[derive(Debug, Deserialize)]
pub struct InventoryBalancesQuery {
    /// Optional warehouse filter.
    pub warehouse_id: Option<i64>,
}

/// Lists live inventory balances across warehouses and items.
#[get("/api/v1/trading/inventory-balances")]
pub async fn list_inventory_balances(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<InventoryBalancesQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, i64, String, String, String, Decimal, Decimal)>(
        "SELECT ib.warehouse_id, w.code, w.name, ib.item_id, i.sku, i.name, i.uom, ib.qty_on_hand, ib.total_value
         FROM inventory_balances ib
         JOIN warehouses w ON w.company_id = ib.company_id AND w.id = ib.warehouse_id
         JOIN items i ON i.company_id = ib.company_id AND i.id = ib.item_id
         WHERE ib.company_id = $1 AND ($2::bigint IS NULL OR ib.warehouse_id = $2)
         ORDER BY w.code ASC, i.sku ASC",
    )
    .bind(&client.company_id)
    .bind(query.warehouse_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let dtos: Vec<InventoryBalanceDto> = rows
        .into_iter()
        .map(
            |(
                warehouse_id,
                warehouse_code,
                warehouse_name,
                item_id,
                item_sku,
                item_name,
                uom,
                qty_on_hand,
                total_value,
            )| {
                let avg_unit_cost = if qty_on_hand > Decimal::ZERO {
                    (total_value / qty_on_hand).round_dp(4)
                } else {
                    Decimal::ZERO
                };
                InventoryBalanceDto {
                    warehouse_id,
                    warehouse_code,
                    warehouse_name,
                    item_id,
                    item_sku,
                    item_name,
                    uom,
                    qty_on_hand,
                    avg_unit_cost,
                    total_value,
                }
            },
        )
        .collect();
    Ok(HttpResponse::Ok().json(dtos))
}

/// Movement type for multi-line warehouse vouchers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum InventoryVoucherType {
    /// Non-purchase goods receipt (`Dr 15x / Cr counterpart`).
    Receipt,
    /// Non-sale goods issue (`Dr counterpart / Cr 15x`).
    Issue,
    /// Internal warehouse transfer (`TRANSFER_OUT` + `TRANSFER_IN`, `gl_impact = false`).
    Transfer,
}

/// A single item line in `POST /api/v1/trading/inventory-vouchers`.
#[derive(Debug, Clone, Deserialize)]
pub struct InventoryVoucherLineInput {
    /// Item ID.
    pub item_id: i64,
    /// Quantity (`> 0`).
    pub qty: Decimal,
    /// Unit cost (`>= 0`, required for `RECEIPT`).
    #[serde(default)]
    pub unit_cost: Option<Decimal>,
}

/// Request payload for `POST /api/v1/trading/inventory-vouchers`.
#[derive(Debug, Deserialize)]
pub struct InventoryVoucherRequest {
    /// `RECEIPT` | `ISSUE` | `TRANSFER`.
    pub movement_type: InventoryVoucherType,
    /// Source warehouse (or target warehouse for `RECEIPT`).
    pub warehouse_id: i64,
    /// Destination warehouse (required for `TRANSFER`, must differ from `warehouse_id`).
    #[serde(default)]
    pub to_warehouse_id: Option<i64>,
    /// Counterpart GL account (required for `RECEIPT` and `ISSUE`).
    #[serde(default)]
    pub counterpart_account_code: Option<String>,
    /// Posting / movement date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Item lines (`>= 1`).
    pub lines: Vec<InventoryVoucherLineInput>,
}

/// Response payload for `POST /api/v1/trading/inventory-vouchers`.
#[derive(Debug, Serialize)]
pub struct InventoryVoucherResponse {
    /// Applied movement type.
    pub movement_type: InventoryVoucherType,
    /// Posted GL voucher (`None` for `TRANSFER`).
    pub voucher: Option<VoucherDto>,
    /// Total quantity moved.
    pub total_qty: Decimal,
    /// Total inventory value moved.
    pub total_value: Decimal,
    /// Whether GL entries were created (`false` for `TRANSFER`).
    pub gl_impact: bool,
    /// True when replayed via idempotency key.
    pub replayed: bool,
}

/// Validates multi-line warehouse voucher request and aggregates quantities by `item_id`.
pub fn validate_inventory_voucher_request(
    req: &InventoryVoucherRequest,
) -> Result<(Decimal, BTreeMap<i64, Decimal>), ApiError> {
    if req.description.trim().is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "description must not be empty".to_string(),
        ));
    }
    let idem_len = req.idempotency_key.trim().len();
    if idem_len == 0 || idem_len > 48 {
        return Err(ApiError::UnprocessableEntity(
            "idempotency_key must be 1..=48 characters".to_string(),
        ));
    }
    if req.lines.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "lines must not be empty".to_string(),
        ));
    }
    match req.movement_type {
        InventoryVoucherType::Transfer => {
            let to_wh = req.to_warehouse_id.ok_or_else(|| {
                ApiError::UnprocessableEntity(
                    "to_warehouse_id is required for TRANSFER".to_string(),
                )
            })?;
            if to_wh == req.warehouse_id {
                return Err(ApiError::UnprocessableEntity(
                    "source and destination warehouses must differ".to_string(),
                ));
            }
        }
        InventoryVoucherType::Receipt | InventoryVoucherType::Issue => {
            let acc = req
                .counterpart_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            if acc.is_none() {
                return Err(ApiError::UnprocessableEntity(
                    "counterpart_account_code is required for RECEIPT/ISSUE".to_string(),
                ));
            }
        }
    }

    let mut total_qty = Decimal::ZERO;
    let mut qty_by_item: BTreeMap<i64, Decimal> = BTreeMap::new();
    for line in &req.lines {
        if line.qty <= Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "each line qty must be > 0".to_string(),
            ));
        }
        if req.movement_type == InventoryVoucherType::Receipt {
            let uc = line.unit_cost.unwrap_or(Decimal::ZERO);
            if uc < Decimal::ZERO {
                return Err(ApiError::UnprocessableEntity(
                    "unit_cost must be >= 0 for RECEIPT".to_string(),
                ));
            }
        }
        total_qty += line.qty;
        *qty_by_item.entry(line.item_id).or_insert(Decimal::ZERO) += line.qty;
    }
    Ok((total_qty, qty_by_item))
}

/// Posts a multi-line warehouse voucher (`RECEIPT`, `ISSUE`, or `TRANSFER`) atomically.
#[post("/api/v1/trading/inventory-vouchers")]
pub async fn post_inventory_voucher(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<InventoryVoucherRequest>,
) -> Result<HttpResponse, ApiError> {
    let (total_qty, qty_by_item) = validate_inventory_voucher_request(&body)?;
    let idem_key = body.idempotency_key.trim();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // 1. Idempotency check BEFORE period-lock and stock-lock checks
    if body.movement_type == InventoryVoucherType::Transfer {
        let existing_xfer = sqlx::query_as::<_, (i64, i64, NaiveDate, Decimal, Decimal)>(
            "SELECT t_out.warehouse_id, t_in.warehouse_id, t_out.movement_date, SUM(t_out.qty), SUM(t_out.total_cost)
             FROM inventory_movements t_out
             JOIN inventory_movements t_in
               ON t_in.company_id = t_out.company_id
              AND t_in.source_ref = t_out.source_ref
              AND t_in.item_id = t_out.item_id
              AND t_in.movement_type = 'TRANSFER_IN'
             WHERE t_out.company_id = $1 AND t_out.movement_type = 'TRANSFER_OUT'
               AND split_part(t_out.source_ref, ':', 1) = $2
             GROUP BY t_out.warehouse_id, t_in.warehouse_id, t_out.movement_date",
        )
        .bind(&client.company_id)
        .bind(idem_key)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if let Some((ex_from, ex_to, ex_date, ex_qty, ex_val)) = existing_xfer {
            if Some(ex_to) != body.to_warehouse_id
                || ex_from != body.warehouse_id
                || ex_date != body.posting_date
                || ex_qty != total_qty
            {
                return Err(ApiError::Conflict(
                    "idempotency_key already used with a different transfer payload".to_string(),
                ));
            }
            let _ = tx.rollback().await;
            return Ok(HttpResponse::Ok().json(InventoryVoucherResponse {
                movement_type: InventoryVoucherType::Transfer,
                voucher: None,
                total_qty,
                total_value: ex_val,
                gl_impact: false,
                replayed: true,
            }));
        }
    } else if let Some((v_id, v_num, v_date, v_period, v_desc, v_status)) =
        sqlx::query_as::<_, (i64, String, NaiveDate, String, String, String)>(
            "SELECT id, voucher_number, posting_date, period_code, description, status
             FROM vouchers WHERE company_id = $1 AND idempotency_key = $2",
        )
        .bind(&client.company_id)
        .bind(idem_key)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        let expected_mvt = if body.movement_type == InventoryVoucherType::Receipt {
            "RECEIPT"
        } else {
            "ISSUE"
        };
        let (ex_mvt, ex_wh, ex_qty, ex_val) = sqlx::query_as::<_, (Option<String>, Option<i64>, Decimal, Decimal)>(
            "SELECT MIN(movement_type), MIN(warehouse_id), COALESCE(SUM(qty), 0), COALESCE(SUM(total_cost), 0)
             FROM inventory_movements WHERE company_id = $1 AND voucher_id = $2",
        )
        .bind(&client.company_id)
        .bind(v_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if v_date != body.posting_date
            || v_desc != body.description.trim()
            || ex_mvt.as_deref() != Some(expected_mvt)
            || ex_wh != Some(body.warehouse_id)
            || ex_qty != total_qty
        {
            return Err(ApiError::Conflict(
                "idempotency_key already used with a different payload".to_string(),
            ));
        }
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(InventoryVoucherResponse {
            movement_type: body.movement_type,
            voucher: Some(VoucherDto {
                id: v_id,
                voucher_number: v_num,
                posting_date: v_date,
                period_code: v_period,
                description: v_desc,
                status: v_status,
            }),
            total_qty,
            total_value: ex_val,
            gl_impact: true,
            replayed: true,
        }));
    }

    // 2. Period lock BEFORE stock lock
    ensure_open_period(&mut tx, &client.company_id, body.posting_date).await?;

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

    if body.movement_type == InventoryVoucherType::Transfer {
        let to_wh = body.to_warehouse_id.unwrap_or_default();
        let to_exists = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM warehouses WHERE company_id = $1 AND id = $2",
        )
        .bind(&client.company_id)
        .bind(to_wh)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if to_exists == 0 {
            return Err(ApiError::NotFound(format!("warehouse {to_wh} not found")));
        }

        let (low_wh, high_wh) = if body.warehouse_id < to_wh {
            (body.warehouse_id, to_wh)
        } else {
            (to_wh, body.warehouse_id)
        };

        let mut total_value = Decimal::ZERO;
        for (&item_id, &item_qty) in &qty_by_item {
            let item_exists = sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM items WHERE company_id = $1 AND id = $2",
            )
            .bind(&client.company_id)
            .bind(item_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
            if item_exists == 0 {
                return Err(ApiError::NotFound(format!("item {item_id} not found")));
            }
            let _ = sqlx::query(
                "SELECT warehouse_id FROM inventory_balances
                 WHERE company_id = $1 AND item_id = $2 AND warehouse_id IN ($3, $4)
                 ORDER BY warehouse_id FOR UPDATE",
            )
            .bind(&client.company_id)
            .bind(item_id)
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
            .bind(body.warehouse_id)
            .bind(item_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
            let (eq, ev) = existing.unwrap_or((Decimal::ZERO, Decimal::ZERO));
            let (avg_cost, xfer_val, rem_val) = compute_issue_cost(eq, ev, item_qty)?;
            total_value += xfer_val;

            sqlx::query(
                "UPDATE inventory_balances SET qty_on_hand = $1, total_value = $2
                 WHERE company_id = $3 AND warehouse_id = $4 AND item_id = $5",
            )
            .bind(eq - item_qty)
            .bind(rem_val)
            .bind(&client.company_id)
            .bind(body.warehouse_id)
            .bind(item_id)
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
            .bind(to_wh)
            .bind(item_id)
            .bind(item_qty)
            .bind(xfer_val)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

            let line_source_ref = format!("{idem_key}:{item_id}");
            sqlx::query(
                "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, source_ref)
                 VALUES ($1, $2, $3, 'TRANSFER_OUT', $4, $5, $6, $7, $9),
                        ($1, $8, $3, 'TRANSFER_IN', $4, $5, $6, $7, $9)",
            )
            .bind(&client.company_id)
            .bind(body.warehouse_id)
            .bind(item_id)
            .bind(body.posting_date)
            .bind(item_qty)
            .bind(avg_cost)
            .bind(xfer_val)
            .bind(to_wh)
            .bind(&line_source_ref)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        }

        sqlx::query(
            "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
             VALUES ($1, $2, 'TRADING_INVENTORY_TRANSFER', 'inventory', $3, $4::jsonb)",
        )
        .bind(&client.company_id)
        .bind(user.user_id)
        .bind(idem_key)
        .bind(serde_json::json!({ "from_warehouse_id": body.warehouse_id, "to_warehouse_id": to_wh, "total_qty": total_qty, "total_value": total_value }).to_string())
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        tx.commit()
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        return Ok(HttpResponse::Created().json(InventoryVoucherResponse {
            movement_type: InventoryVoucherType::Transfer,
            voucher: None,
            total_qty,
            total_value,
            gl_impact: false,
            replayed: false,
        }));
    }

    // RECEIPT or ISSUE (multi-line with GL)
    let counterpart = body
        .counterpart_account_code
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_string();

    let mut inv_by_acc: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut item_updates: Vec<(i64, Decimal, Decimal, Decimal, Decimal, Decimal)> = Vec::new();
    let mut total_value = Decimal::ZERO;

    if body.movement_type == InventoryVoucherType::Receipt {
        for line in &body.lines {
            let gl_inv = sqlx::query_scalar::<_, String>(
                "SELECT gl_inventory_account FROM items WHERE company_id = $1 AND id = $2",
            )
            .bind(&client.company_id)
            .bind(line.item_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
            .ok_or_else(|| ApiError::NotFound(format!("item {} not found", line.item_id)))?;
            let uc = line.unit_cost.unwrap_or(Decimal::ZERO).round_dp(4);
            let val = (line.qty * uc).round_dp(4);
            total_value += val;
            *inv_by_acc.entry(gl_inv).or_insert(Decimal::ZERO) += val;
            item_updates.push((
                line.item_id,
                line.qty,
                uc,
                val,
                Decimal::ZERO,
                Decimal::ZERO,
            ));
        }
    } else {
        for (&item_id, &item_qty) in &qty_by_item {
            let gl_inv = sqlx::query_scalar::<_, String>(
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
            let (eq, ev) = existing.unwrap_or((Decimal::ZERO, Decimal::ZERO));
            let (avg_cost, issue_val, rem_val) = compute_issue_cost(eq, ev, item_qty)?;
            total_value += issue_val;
            *inv_by_acc.entry(gl_inv).or_insert(Decimal::ZERO) += issue_val;
            item_updates.push((
                item_id,
                item_qty,
                avg_cost,
                issue_val,
                eq - item_qty,
                rem_val,
            ));
        }
    }

    let mut voucher_lines: Vec<VoucherLineInput> = Vec::new();
    if body.movement_type == InventoryVoucherType::Receipt {
        for (acc, amt) in &inv_by_acc {
            if *amt > Decimal::ZERO {
                voucher_lines.push(VoucherLineInput {
                    account_code: acc.clone(),
                    debit: *amt,
                    credit: Decimal::ZERO,
                });
            }
        }
        voucher_lines.push(VoucherLineInput {
            account_code: counterpart,
            debit: Decimal::ZERO,
            credit: total_value,
        });
    } else {
        voucher_lines.push(VoucherLineInput {
            account_code: counterpart,
            debit: total_value,
            credit: Decimal::ZERO,
        });
        for (acc, amt) in &inv_by_acc {
            if *amt > Decimal::ZERO {
                voucher_lines.push(VoucherLineInput {
                    account_code: acc.clone(),
                    debit: Decimal::ZERO,
                    credit: *amt,
                });
            }
        }
    }

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        idem_key,
        &voucher_lines,
    )
    .await?;

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(InventoryVoucherResponse {
            movement_type: body.movement_type,
            voucher: Some(voucher),
            total_qty,
            total_value,
            gl_impact: true,
            replayed: true,
        }));
    }

    let mvt_type_str = if body.movement_type == InventoryVoucherType::Receipt {
        "RECEIPT"
    } else {
        "ISSUE"
    };
    for (item_id, qty, uc, val, rem_qty, rem_val) in item_updates {
        if body.movement_type == InventoryVoucherType::Receipt {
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
            .bind(val)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        } else {
            sqlx::query(
                "UPDATE inventory_balances SET qty_on_hand = $1, total_value = $2
                 WHERE company_id = $3 AND warehouse_id = $4 AND item_id = $5",
            )
            .bind(rem_qty)
            .bind(rem_val)
            .bind(&client.company_id)
            .bind(body.warehouse_id)
            .bind(item_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        }
        sqlx::query(
            "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(&client.company_id)
        .bind(body.warehouse_id)
        .bind(item_id)
        .bind(mvt_type_str)
        .bind(body.posting_date)
        .bind(qty)
        .bind(uc)
        .bind(val)
        .bind(voucher.id)
        .bind(idem_key)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'TRADING_INVENTORY_VOUCHER', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(serde_json::json!({ "movement_type": mvt_type_str, "warehouse_id": body.warehouse_id, "total_qty": total_qty, "total_value": total_value }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(InventoryVoucherResponse {
        movement_type: body.movement_type,
        voucher: Some(voucher),
        total_qty,
        total_value,
        gl_impact: true,
        replayed: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_transfer() -> InventoryVoucherRequest {
        InventoryVoucherRequest {
            movement_type: InventoryVoucherType::Transfer,
            warehouse_id: 1,
            to_warehouse_id: Some(2),
            counterpart_account_code: None,
            posting_date: NaiveDate::from_ymd_opt(2026, 12, 30).expect("valid date"),
            description: "Điều chuyển kho T12".to_string(),
            idempotency_key: "inv-xfer-1".to_string(),
            lines: vec![
                InventoryVoucherLineInput {
                    item_id: 20,
                    qty: Decimal::new(2, 0),
                    unit_cost: None,
                },
                InventoryVoucherLineInput {
                    item_id: 10,
                    qty: Decimal::new(3, 0),
                    unit_cost: None,
                },
            ],
        }
    }

    #[test]
    fn validates_transfer_and_aggregates_sorted_items() {
        let (qty, map) = validate_inventory_voucher_request(&sample_transfer()).expect("valid");
        assert_eq!(qty, Decimal::new(5, 0));
        let keys: Vec<i64> = map.keys().copied().collect();
        assert_eq!(keys, vec![10, 20]);
    }

    #[test]
    fn rejects_same_warehouse_missing_counterpart_and_bad_qty() {
        let mut same = sample_transfer();
        same.to_warehouse_id = Some(1);
        assert!(validate_inventory_voucher_request(&same).is_err());

        let mut no_acc = sample_transfer();
        no_acc.movement_type = InventoryVoucherType::Issue;
        assert!(validate_inventory_voucher_request(&no_acc).is_err());

        let mut bad_qty = sample_transfer();
        bad_qty.lines[0].qty = Decimal::ZERO;
        assert!(validate_inventory_voucher_request(&bad_qty).is_err());
    }
}
