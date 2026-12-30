//! HTTP handlers for `POST` and `GET /api/v1/accounting/opening-balances`.

use crate::{
    accounting_core::{
        VoucherLineInput,
        context::ActiveClient,
        foundation::ensure_open_period,
        opening_subledger::{
            OpeningArApItemInput, OpeningInventoryItemInput, build_opening_cutover_lines,
            compute_opening_payload_hash, persist_opening_subledgers_in_tx,
            reverse_prior_opening_if_safe_in_tx,
        },
        validate_voucher_lines,
        vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::{AuthenticatedUser, require_chief_or_admin},
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Single account opening balance input row.
#[derive(Debug, Deserialize, Serialize)]
pub struct OpeningBalanceRow {
    /// Chart of Accounts code (e.g. `1111`, `4111`).
    pub code: String,
    /// Opening debit balance (`>= 0`).
    pub debit: Decimal,
    /// Opening credit balance (`>= 0`).
    pub credit: Decimal,
}

/// Request payload for `POST /api/v1/accounting/opening-balances`.
#[derive(Debug, Deserialize)]
pub struct OpeningBalancesRequest {
    /// Optional opening posting date (defaults to earliest open period `start_date`).
    pub posting_date: Option<NaiveDate>,
    /// Optional client-supplied idempotency key.
    pub idempotency_key: Option<String>,
    /// Non-control account opening balance rows (`SUM(debit) == SUM(credit) > 0` combined with subledgers).
    pub rows: Vec<OpeningBalanceRow>,
    /// Partner-level AR/AP opening items (`131*`, `331*`).
    #[serde(default)]
    pub ar_ap_items: Vec<OpeningArApItemInput>,
    /// Warehouse/item-level inventory opening items (`151`–`153`, `155`–`158`).
    #[serde(default)]
    pub inventory_items: Vec<OpeningInventoryItemInput>,
}

/// Validates and converts opening balance rows into double-entry `VoucherLineInput`s.
pub fn validate_opening_rows(
    rows: &[OpeningBalanceRow],
) -> Result<Vec<VoucherLineInput>, ApiError> {
    let lines: Vec<VoucherLineInput> = rows
        .iter()
        .filter(|r| !(r.debit == Decimal::ZERO && r.credit == Decimal::ZERO))
        .map(|r| VoucherLineInput {
            account_code: r.code.trim().to_string(),
            debit: r.debit,
            credit: r.credit,
        })
        .collect();
    validate_voucher_lines(&lines).map_err(|e| ApiError::UnprocessableEntity(e.to_string()))?;
    Ok(lines)
}

/// Splits a net `(debit - credit)` balance into `(debit, credit)` non-negative columns.
pub fn split_debit_credit_net(net: Decimal) -> (Decimal, Decimal) {
    if net >= Decimal::ZERO {
        (net, Decimal::ZERO)
    } else {
        (Decimal::ZERO, -net)
    }
}

/// Posts balanced opening balances atomically as a `POSTED` voucher with subledger seeding and `OPENING_BALANCES` audit log.
#[post("/api/v1/accounting/opening-balances")]
pub async fn post_opening_balances(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<OpeningBalancesRequest>,
) -> Result<HttpResponse, ApiError> {
    require_chief_or_admin(&user)?;
    let gl_tuples: Vec<(String, Decimal, Decimal)> = body
        .rows
        .iter()
        .map(|r| (r.code.trim().to_string(), r.debit, r.credit))
        .collect();
    let lines = build_opening_cutover_lines(&gl_tuples, &body.ar_ap_items, &body.inventory_items)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let posting_date = match body.posting_date {
        Some(d) => d,
        None => sqlx::query_scalar::<_, NaiveDate>(
            "SELECT start_date FROM accounting_periods
             WHERE company_id = $1 AND is_closed = FALSE
             ORDER BY start_date ASC LIMIT 1",
        )
        .bind(&client.company_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .ok_or_else(|| ApiError::UnprocessableEntity("no open accounting period".to_string()))?,
    };

    let idem = body
        .idempotency_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("OPENING-{posting_date}"));

    let payload_hash = compute_opening_payload_hash(
        posting_date,
        &gl_tuples,
        &body.ar_ap_items,
        &body.inventory_items,
    );

    // Check idempotency before locking/mutating
    let existing_idem: Option<(i64, String)> = sqlx::query_as(
        "SELECT id, voucher_number FROM vouchers WHERE company_id = $1 AND idempotency_key = $2",
    )
    .bind(&client.company_id)
    .bind(&idem)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if let Some((prev_id, prev_number)) = existing_idem {
        let prev_hash: Option<String> = sqlx::query_scalar(
            "SELECT details->>'payload_hash'
             FROM audit_logs
             WHERE company_id = $1 AND action = 'OPENING_BALANCES' AND entity_id = $2
             ORDER BY id DESC LIMIT 1",
        )
        .bind(&client.company_id)
        .bind(prev_id.to_string())
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .flatten();

        if let Some(h) = prev_hash
            && h != payload_hash
        {
            tx.rollback()
                .await
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            return Err(ApiError::Conflict(
                "IDEMPOTENCY_KEY_CONFLICT: opening balance payload differs".into(),
            ));
        }

        tx.rollback()
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher_id": prev_id,
            "voucher_number": prev_number,
            "posting_date": posting_date,
            "replayed": true
        })));
    }

    // Lock target accounting_periods row BEFORE any inventory_balances FOR UPDATE/UPDATE
    ensure_open_period(&mut tx, &client.company_id, posting_date).await?;

    // Check for an active prior OPENING_BALANCES voucher and safely reverse if no downstream activity
    let active_opening_id: Option<i64> = sqlx::query_scalar(
        "SELECT v.id
         FROM vouchers v
         JOIN audit_logs a
           ON a.company_id = v.company_id
          AND a.entity_type = 'voucher'
          AND a.entity_id = v.id::text
          AND a.action = 'OPENING_BALANCES'
         WHERE v.company_id = $1
           AND v.status = 'POSTED'
         ORDER BY v.id DESC LIMIT 1",
    )
    .bind(&client.company_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if let Some(prev_vid) = active_opening_id {
        reverse_prior_opening_if_safe_in_tx(&mut tx, &client.company_id, user.user_id, prev_vid)
            .await?;
    }

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        posting_date,
        "Số dư đầu kỳ",
        &idem,
        &lines,
    )
    .await?;

    if !created {
        // Concurrent request won the race on `idempotency_key`; verify subledger payload_hash too.
        let winner_hash: Option<String> = sqlx::query_scalar(
            "SELECT details->>'payload_hash'
             FROM audit_logs
             WHERE company_id = $1 AND action = 'OPENING_BALANCES' AND entity_id = $2
             ORDER BY id DESC LIMIT 1",
        )
        .bind(&client.company_id)
        .bind(voucher.id.to_string())
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .flatten();

        tx.rollback()
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

        if let Some(h) = winner_hash
            && h != payload_hash
        {
            return Err(ApiError::Conflict(
                "IDEMPOTENCY_KEY_CONFLICT: opening balance payload differs".into(),
            ));
        }
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher_id": voucher.id,
            "voucher_number": voucher.voucher_number,
            "posting_date": posting_date,
            "replayed": true
        })));
    }

    persist_opening_subledgers_in_tx(
        &mut tx,
        &client.company_id,
        &voucher,
        &body.ar_ap_items,
        &body.inventory_items,
    )
    .await?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'OPENING_BALANCES', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(
        serde_json::json!({
            "voucher_number": voucher.voucher_number,
            "posting_date": posting_date.to_string(),
            "line_count": lines.len(),
            "ar_ap_count": body.ar_ap_items.len(),
            "inventory_count": body.inventory_items.len(),
            "payload_hash": payload_hash,
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "voucher_id": voucher.id,
        "voucher_number": voucher.voucher_number,
        "posting_date": posting_date,
        "replayed": false
    })))
}

/// Returns the latest posted opening balances (`GL` + `ar_ap_items` + `inventory_items` snapshot).
#[get("/api/v1/accounting/opening-balances")]
pub async fn get_opening_balances(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let latest: Option<(i64, NaiveDate)> = sqlx::query_as(
        "SELECT v.id, v.posting_date
         FROM vouchers v
         JOIN audit_logs a
           ON a.company_id = v.company_id
          AND a.entity_type = 'voucher'
          AND a.entity_id = v.id::text
          AND a.action = 'OPENING_BALANCES'
         WHERE v.company_id = $1 AND v.status = 'POSTED'
         ORDER BY v.id DESC LIMIT 1",
    )
    .bind(&client.company_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let Some((vid, posting_date)) = latest else {
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher_id": null,
            "posting_date": null,
            "rows": [],
            "ar_ap_items": [],
            "inventory_items": []
        })));
    };

    let rows = sqlx::query_as::<_, (String, Decimal, Decimal)>(
        "SELECT account_code, debit, credit
         FROM voucher_lines
         WHERE company_id = $1 AND voucher_id = $2
         ORDER BY line_no ASC",
    )
    .bind(&client.company_id)
    .bind(vid)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<OpeningBalanceRow> = rows
        .into_iter()
        .map(|(code, debit, credit)| OpeningBalanceRow {
            code,
            debit,
            credit,
        })
        .collect();

    type ArApSnapshotRow = (
        String,
        i64,
        String,
        String,
        String,
        Decimal,
        Option<Decimal>,
        Decimal,
        Decimal,
    );
    let ar_ap_rows = sqlx::query_as::<_, ArApSnapshotRow>(
        "SELECT partner_type, partner_id, account_code, reference_no, currency_code, exchange_rate, foreign_amount, debit, credit
         FROM opening_ar_ap_items
         WHERE company_id = $1 AND voucher_id = $2
         ORDER BY id ASC",
    )
    .bind(&client.company_id)
    .bind(vid)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ar_ap_items: Vec<OpeningArApItemInput> = ar_ap_rows
        .into_iter()
        .map(
            |(
                partner_type,
                partner_id,
                account_code,
                reference_no,
                currency_code,
                exchange_rate,
                foreign_amount,
                debit,
                credit,
            )| OpeningArApItemInput {
                partner_type,
                partner_id,
                account_code,
                reference_no,
                currency_code,
                exchange_rate,
                foreign_amount,
                debit,
                credit,
            },
        )
        .collect();

    let inv_rows = sqlx::query_as::<_, (i64, i64, String, Decimal, Decimal)>(
        "SELECT warehouse_id, item_id, account_code, qty_on_hand, total_value
         FROM opening_inventory_items
         WHERE company_id = $1 AND voucher_id = $2
         ORDER BY id ASC",
    )
    .bind(&client.company_id)
    .bind(vid)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let inventory_items: Vec<OpeningInventoryItemInput> = inv_rows
        .into_iter()
        .map(
            |(warehouse_id, item_id, account_code, qty_on_hand, total_value)| {
                OpeningInventoryItemInput {
                    warehouse_id,
                    item_id,
                    account_code,
                    qty_on_hand,
                    total_value,
                }
            },
        )
        .collect();

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "voucher_id": vid,
        "posting_date": posting_date,
        "rows": items,
        "ar_ap_items": ar_ap_items,
        "inventory_items": inventory_items
    })))
}
