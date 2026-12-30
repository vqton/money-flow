//! Standalone post-hoc AR/AP debt clearing (`Cấn trừ công nợ`) for 131 & 331.

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
    treasury::allocation::compute_fx_allocation_item,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use std::collections::{BTreeMap, BTreeSet};

/// Query parameters for unapplied AR/AP credits.
#[derive(Debug, Deserialize)]
pub struct UnappliedCreditsQuery {
    /// `CUSTOMER` or `SUPPLIER`.
    pub partner_type: String,
    /// Optional partner ID filter.
    pub partner_id: Option<i64>,
}

/// Unapplied `DECREASE` subledger document available for clearing (`Cấn trừ công nợ`).
#[derive(Debug, Serialize)]
pub struct UnappliedCreditDto {
    /// Settlement/advance/return voucher ID.
    pub voucher_id: i64,
    /// Voucher number.
    pub voucher_number: String,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Partner ID.
    pub partner_id: i64,
    /// Original amount (VND).
    pub original_amount: Decimal,
    /// Already allocated amount (VND).
    pub allocated_amount: Decimal,
    /// Remaining unapplied amount (VND).
    pub unapplied_amount: Decimal,
    /// Currency code (`VND`, `USD`, etc.).
    pub currency_code: String,
    /// Booked exchange rate to VND.
    pub exchange_rate: Decimal,
    /// Original foreign-currency amount (when non-VND).
    pub original_foreign_amount: Option<Decimal>,
    /// Already allocated foreign-currency amount.
    pub allocated_foreign_amount: Decimal,
    /// Remaining unapplied foreign-currency amount.
    pub unapplied_foreign_amount: Option<Decimal>,
}

/// One clearing pair between an unapplied `DECREASE` voucher and an open `INCREASE` invoice.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ClearDebtItem {
    /// Source unapplied credit/advance/return voucher ID (`direction = 'DECREASE'`).
    pub settlement_voucher_id: i64,
    /// Target open invoice voucher ID (`direction = 'INCREASE'`).
    pub invoice_voucher_id: i64,
    /// Amount to clear (`> 0`; VND for VND, or foreign amount when `foreign_amount` omitted).
    pub amount: Decimal,
    /// Optional explicit foreign-currency amount (`> 0`).
    #[serde(default)]
    pub foreign_amount: Option<Decimal>,
}

/// Request payload for `POST /api/v1/treasury/ar-ap/clear`.
#[derive(Debug, Deserialize)]
pub struct ClearDebtRequest {
    /// `CUSTOMER` or `SUPPLIER`.
    pub partner_type: String,
    /// Partner ID.
    pub partner_id: i64,
    /// Clearing effective date (used for FX realization period lock if applicable).
    pub clearing_date: NaiveDate,
    /// Currency code (`VND` default).
    #[serde(default)]
    pub currency_code: Option<String>,
    /// Client-supplied idempotency key (`1..=64` chars).
    pub idempotency_key: String,
    /// Clearing pairs (`>= 1`).
    pub items: Vec<ClearDebtItem>,
}

/// Response payload for `POST /api/v1/treasury/ar-ap/clear`.
#[derive(Debug, Serialize)]
pub struct ClearDebtResponse {
    /// Clearing run ID.
    pub clearing_run_id: i64,
    /// `CUSTOMER` or `SUPPLIER`.
    pub partner_type: String,
    /// Partner ID.
    pub partner_id: i64,
    /// Total cleared booked VND on `131`/`331`.
    pub total_cleared_vnd: Decimal,
    /// Realized FX gain (`515`, `>= 0`).
    pub fx_gain_515: Decimal,
    /// Realized FX loss (`635`, `>= 0`).
    pub fx_loss_635: Decimal,
    /// Optional FX realization voucher ID when `515`/`635` posted.
    pub fx_voucher_id: Option<i64>,
    /// Number of cleared invoice-settlement pairs.
    pub cleared_count: usize,
    /// True when replayed via `idempotency_key`.
    pub replayed: bool,
}

fn validate_partner_type(raw: &str) -> Result<&str, ApiError> {
    match raw {
        "CUSTOMER" | "SUPPLIER" => Ok(raw),
        _ => Err(ApiError::UnprocessableEntity(
            "partner_type must be CUSTOMER or SUPPLIER".to_string(),
        )),
    }
}

fn normalize_currency(raw: Option<&str>) -> String {
    raw.map(|s| s.trim().to_uppercase())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "VND".to_string())
}

fn compute_payload_hash(
    partner_type: &str,
    partner_id: i64,
    clearing_date: NaiveDate,
    currency_code: &str,
    items: &[ClearDebtItem],
) -> String {
    let mut sorted = items.to_vec();
    sorted.sort_by_key(|i| (i.settlement_voucher_id, i.invoice_voucher_id));
    let canonical = serde_json::json!({
        "partner_type": partner_type,
        "partner_id": partner_id,
        "clearing_date": clearing_date.to_string(),
        "currency_code": currency_code,
        "items": sorted.iter().map(|i| serde_json::json!({
            "s": i.settlement_voucher_id,
            "i": i.invoice_voucher_id,
            "a": i.amount.normalize().to_string(),
            "f": i.foreign_amount.map(|f| f.normalize().to_string()),
        })).collect::<Vec<_>>(),
    });
    let mut hasher = Sha256::new();
    hasher.update(canonical.to_string().as_bytes());
    format!("{:x}", hasher.finalize())
}

fn validate_clear_request(req: &ClearDebtRequest) -> Result<(&str, String, String), ApiError> {
    let partner_type = validate_partner_type(req.partner_type.trim())?;
    let idem = req.idempotency_key.trim();
    if idem.is_empty() || idem.len() > 64 {
        return Err(ApiError::UnprocessableEntity(
            "idempotency_key must be 1..=64 characters".to_string(),
        ));
    }
    if req.items.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "items must contain at least one clearing pair".to_string(),
        ));
    }
    let mut seen_pairs = BTreeSet::new();
    for item in &req.items {
        if item.amount <= Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "clearing amount must be > 0".to_string(),
            ));
        }
        if let Some(fx) = item.foreign_amount
            && fx <= Decimal::ZERO
        {
            return Err(ApiError::UnprocessableEntity(
                "clearing foreign_amount must be > 0".to_string(),
            ));
        }
        if !seen_pairs.insert((item.settlement_voucher_id, item.invoice_voucher_id)) {
            return Err(ApiError::UnprocessableEntity(format!(
                "duplicate clearing pair ({}, {})",
                item.settlement_voucher_id, item.invoice_voucher_id
            )));
        }
    }
    let currency = normalize_currency(req.currency_code.as_deref());
    let hash = compute_payload_hash(
        partner_type,
        req.partner_id,
        req.clearing_date,
        &currency,
        &req.items,
    );
    Ok((partner_type, currency, hash))
}

/// Lists unapplied `DECREASE` documents (`131`/`331` advances, unapplied settlements, returns).
#[get("/api/v1/treasury/ar-ap/unapplied-credits")]
pub async fn list_unapplied_credits(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<UnappliedCreditsQuery>,
) -> Result<HttpResponse, ApiError> {
    let partner_type = validate_partner_type(query.partner_type.trim())?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let rows = sqlx::query_as::<
        _,
        (
            i64,
            String,
            NaiveDate,
            i64,
            Decimal,
            Decimal,
            String,
            Decimal,
            Option<Decimal>,
            Decimal,
        ),
    >(
        "SELECT d.voucher_id,
                v.voucher_number,
                d.posting_date,
                d.partner_id,
                d.amount,
                COALESCE(SUM(CASE WHEN iv.id IS NOT NULL THEN a.amount ELSE 0 END), 0) AS allocated_amount,
                d.currency_code,
                d.exchange_rate,
                d.foreign_amount,
                COALESCE(SUM(CASE WHEN iv.id IS NOT NULL THEN COALESCE(a.foreign_amount, 0) ELSE 0 END), 0) AS allocated_foreign_amount
         FROM ar_ap_ledger d
         JOIN vouchers v ON v.id = d.voucher_id AND v.company_id = d.company_id
         LEFT JOIN ar_ap_allocations a
           ON a.company_id = d.company_id
          AND a.settlement_voucher_id = d.voucher_id
          AND a.partner_type = d.partner_type
          AND a.partner_id = d.partner_id
         LEFT JOIN vouchers iv
           ON iv.id = a.invoice_voucher_id
          AND iv.company_id = a.company_id
          AND iv.status = 'POSTED'
          AND iv.correction_type IS DISTINCT FROM 'FULL_REVERSAL'
         WHERE d.company_id = $1
           AND d.partner_type = $2
           AND ($3::bigint IS NULL OR d.partner_id = $3)
           AND d.direction = 'DECREASE'
           AND v.status = 'POSTED'
           AND v.correction_type IS DISTINCT FROM 'FULL_REVERSAL'
           AND NOT EXISTS (
               SELECT 1 FROM ar_ap_clearing_runs r
               WHERE r.company_id = d.company_id AND r.fx_voucher_id = d.voucher_id
           )
         GROUP BY d.voucher_id, v.voucher_number, d.posting_date, d.partner_id, d.amount,
                  d.currency_code, d.exchange_rate, d.foreign_amount
         HAVING d.amount - COALESCE(SUM(CASE WHEN iv.id IS NOT NULL THEN a.amount ELSE 0 END), 0) > 0
         ORDER BY d.posting_date ASC, d.voucher_id ASC",
    )
    .bind(&client.company_id)
    .bind(partner_type)
    .bind(query.partner_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<UnappliedCreditDto> = rows
        .into_iter()
        .map(
            |(
                voucher_id,
                voucher_number,
                posting_date,
                partner_id,
                original_amount,
                allocated_amount,
                currency_code,
                exchange_rate,
                original_foreign_amount,
                allocated_foreign_amount,
            )| {
                let unapplied_foreign_amount =
                    original_foreign_amount.map(|fx| fx - allocated_foreign_amount);
                UnappliedCreditDto {
                    voucher_id,
                    voucher_number,
                    posting_date,
                    partner_id,
                    original_amount,
                    allocated_amount,
                    unapplied_amount: original_amount - allocated_amount,
                    currency_code,
                    exchange_rate,
                    original_foreign_amount,
                    allocated_foreign_amount,
                    unapplied_foreign_amount,
                }
            },
        )
        .collect();

    Ok(HttpResponse::Ok().json(items))
}

/// Atomically pairs unapplied `DECREASE` vouchers with open `INCREASE` invoices (`Cấn trừ công nợ`).
#[post("/api/v1/treasury/ar-ap/clear")]
pub async fn clear_debt(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<ClearDebtRequest>,
) -> Result<HttpResponse, ApiError> {
    let (partner_type, currency, payload_hash) = validate_clear_request(&body)?;
    let idem_key = body.idempotency_key.trim().to_string();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    // Fast-path idempotency check before checking open/unapplied balances or period lock.
    let existing = sqlx::query_as::<_, (i64, String, Decimal, Decimal, Decimal, Option<i64>)>(
        "SELECT id, payload_hash, total_cleared_vnd, fx_gain_515, fx_loss_635, fx_voucher_id
         FROM ar_ap_clearing_runs
         WHERE company_id = $1 AND idempotency_key = $2",
    )
    .bind(&client.company_id)
    .bind(&idem_key)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if let Some((id, existing_hash, total_vnd, g515, l635, fx_vid)) = existing {
        if existing_hash != payload_hash {
            return Err(ApiError::Conflict(
                "idempotency_key already used with a different clearing payload".to_string(),
            ));
        }
        return Ok(HttpResponse::Ok().json(ClearDebtResponse {
            clearing_run_id: id,
            partner_type: partner_type.to_string(),
            partner_id: body.partner_id,
            total_cleared_vnd: total_vnd,
            fx_gain_515: g515,
            fx_loss_635: l635,
            fx_voucher_id: fx_vid,
            cleared_count: body.items.len(),
            replayed: true,
        }));
    }

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // Lock settlement (DECREASE) rows in deterministic order.
    let mut settlement_ids: Vec<i64> = body.items.iter().map(|i| i.settlement_voucher_id).collect();
    settlement_ids.sort_unstable();
    settlement_ids.dedup();

    let mut settlement_avail: BTreeMap<i64, (Decimal, Option<Decimal>, Decimal)> = BTreeMap::new();
    for sid in &settlement_ids {
        let row = sqlx::query_as::<_, (Decimal, String, Option<Decimal>, Decimal)>(
            "SELECT l.amount, l.currency_code, l.foreign_amount, l.exchange_rate
             FROM ar_ap_ledger l
             JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
             WHERE l.company_id = $1
               AND l.partner_type = $2
               AND l.partner_id = $3
               AND l.voucher_id = $4
               AND l.direction = 'DECREASE'
               AND v.status = 'POSTED'
               AND v.correction_type IS DISTINCT FROM 'FULL_REVERSAL'
             FOR UPDATE OF l",
        )
        .bind(&client.company_id)
        .bind(partner_type)
        .bind(body.partner_id)
        .bind(sid)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let (orig_vnd, s_cur, orig_fx, s_rate) = row.ok_or_else(|| {
            ApiError::UnprocessableEntity(format!(
                "unapplied credit voucher {sid} not found for partner {}",
                body.partner_id
            ))
        })?;
        if s_cur.to_uppercase() != currency {
            return Err(ApiError::UnprocessableEntity(format!(
                "settlement {sid} currency {s_cur} does not match {currency}"
            )));
        }
        let (used_vnd, used_fx): (Decimal, Decimal) = sqlx::query_as(
            "SELECT COALESCE(SUM(a.amount), 0), COALESCE(SUM(COALESCE(a.foreign_amount, 0)), 0)
             FROM ar_ap_allocations a
             JOIN vouchers iv ON iv.id = a.invoice_voucher_id AND iv.company_id = a.company_id
             WHERE a.company_id = $1
               AND a.settlement_voucher_id = $2
               AND a.partner_type = $3
               AND a.partner_id = $4
               AND iv.status = 'POSTED'
               AND iv.correction_type IS DISTINCT FROM 'FULL_REVERSAL'",
        )
        .bind(&client.company_id)
        .bind(sid)
        .bind(partner_type)
        .bind(body.partner_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        settlement_avail.insert(
            *sid,
            (orig_vnd - used_vnd, orig_fx.map(|f| f - used_fx), s_rate),
        );
    }

    // Lock invoice (INCREASE) rows in deterministic order.
    let mut invoice_ids: Vec<i64> = body.items.iter().map(|i| i.invoice_voucher_id).collect();
    invoice_ids.sort_unstable();
    invoice_ids.dedup();

    let mut invoice_avail: BTreeMap<i64, (Decimal, Option<Decimal>, Decimal)> = BTreeMap::new();
    for iid in &invoice_ids {
        let row = sqlx::query_as::<_, (Decimal, String, Option<Decimal>, Decimal)>(
            "SELECT l.amount, l.currency_code, l.foreign_amount, l.exchange_rate
             FROM ar_ap_ledger l
             JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
             WHERE l.company_id = $1
               AND l.partner_type = $2
               AND l.partner_id = $3
               AND l.voucher_id = $4
               AND l.direction = 'INCREASE'
               AND v.status = 'POSTED'
               AND v.correction_type IS DISTINCT FROM 'FULL_REVERSAL'
             FOR UPDATE OF l",
        )
        .bind(&client.company_id)
        .bind(partner_type)
        .bind(body.partner_id)
        .bind(iid)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let (orig_vnd, i_cur, orig_fx, i_rate) = row.ok_or_else(|| {
            ApiError::UnprocessableEntity(format!(
                "open invoice voucher {iid} not found for partner {}",
                body.partner_id
            ))
        })?;
        if i_cur.to_uppercase() != currency {
            return Err(ApiError::UnprocessableEntity(format!(
                "invoice {iid} currency {i_cur} does not match {currency}"
            )));
        }
        let (used_vnd, used_fx): (Decimal, Decimal) = sqlx::query_as(
            "SELECT COALESCE(SUM(a.amount), 0), COALESCE(SUM(COALESCE(a.foreign_amount, 0)), 0)
             FROM ar_ap_allocations a
             JOIN vouchers sv ON sv.id = a.settlement_voucher_id AND sv.company_id = a.company_id
             WHERE a.company_id = $1
               AND a.invoice_voucher_id = $2
               AND a.partner_type = $3
               AND a.partner_id = $4
               AND sv.status = 'POSTED'",
        )
        .bind(&client.company_id)
        .bind(iid)
        .bind(partner_type)
        .bind(body.partner_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        invoice_avail.insert(
            *iid,
            (orig_vnd - used_vnd, orig_fx.map(|f| f - used_fx), i_rate),
        );
    }

    // Plan each pair, check duplicate pairs, and track remaining capacities.
    struct PlannedPair {
        settlement_voucher_id: i64,
        invoice_voucher_id: i64,
        booked_vnd: Decimal,
        foreign_amount: Option<Decimal>,
        realized_fx_diff: Decimal,
    }

    let mut planned = Vec::with_capacity(body.items.len());
    let mut total_cleared_vnd = Decimal::ZERO;
    let mut fx_gain_515 = Decimal::ZERO;
    let mut fx_loss_635 = Decimal::ZERO;

    for item in &body.items {
        let already_paired: bool = sqlx::query_scalar(
            "SELECT EXISTS(
                SELECT 1 FROM ar_ap_allocations
                WHERE company_id = $1
                  AND invoice_voucher_id = $2
                  AND settlement_voucher_id = $3
                  AND partner_type = $4
                  AND partner_id = $5
             )",
        )
        .bind(&client.company_id)
        .bind(item.invoice_voucher_id)
        .bind(item.settlement_voucher_id)
        .bind(partner_type)
        .bind(body.partner_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        if already_paired {
            return Err(ApiError::UnprocessableEntity(format!(
                "pair ({}, {}) is already cleared",
                item.settlement_voucher_id, item.invoice_voucher_id
            )));
        }

        let (s_open_vnd, s_open_fx, s_rate) = settlement_avail
            .get(&item.settlement_voucher_id)
            .copied()
            .ok_or_else(|| ApiError::Internal("missing settlement lock".to_string()))?;
        let (i_open_vnd, i_open_fx, i_rate) = invoice_avail
            .get(&item.invoice_voucher_id)
            .copied()
            .ok_or_else(|| ApiError::Internal("missing invoice lock".to_string()))?;

        let (booked_vnd, fx_opt, diff, gain, loss) = compute_fx_allocation_item(
            partner_type,
            &currency,
            s_rate,
            &currency,
            i_open_vnd,
            i_open_fx,
            i_rate,
            item.amount,
            item.foreign_amount,
        )?;

        let settled_vnd = fx_opt
            .map(|fx| (fx * s_rate).round_dp(0))
            .unwrap_or(booked_vnd);

        if settled_vnd > s_open_vnd {
            return Err(ApiError::UnprocessableEntity(format!(
                "clearing amount ({settled_vnd}) exceeds unapplied credit ({s_open_vnd}) on voucher {}",
                item.settlement_voucher_id
            )));
        }
        if let (Some(fx), Some(s_fx)) = (fx_opt, s_open_fx)
            && fx > s_fx
        {
            return Err(ApiError::UnprocessableEntity(format!(
                "clearing foreign amount ({fx}) exceeds unapplied foreign credit ({s_fx}) on voucher {}",
                item.settlement_voucher_id
            )));
        }

        // Deduct remaining capacities for multi-pair runs.
        settlement_avail.insert(
            item.settlement_voucher_id,
            (
                s_open_vnd - settled_vnd,
                match (s_open_fx, fx_opt) {
                    (Some(a), Some(b)) => Some(a - b),
                    _ => s_open_fx,
                },
                s_rate,
            ),
        );
        invoice_avail.insert(
            item.invoice_voucher_id,
            (
                i_open_vnd - booked_vnd,
                match (i_open_fx, fx_opt) {
                    (Some(a), Some(b)) => Some(a - b),
                    _ => i_open_fx,
                },
                i_rate,
            ),
        );

        total_cleared_vnd += booked_vnd;
        fx_gain_515 += gain;
        fx_loss_635 += loss;
        planned.push(PlannedPair {
            settlement_voucher_id: item.settlement_voucher_id,
            invoice_voucher_id: item.invoice_voucher_id,
            booked_vnd,
            foreign_amount: fx_opt,
            realized_fx_diff: diff,
        });
    }

    // Post realized FX voucher only when FX gain/loss is non-zero.
    let mut fx_voucher_id: Option<i64> = None;
    if fx_gain_515 > Decimal::ZERO || fx_loss_635 > Decimal::ZERO {
        ensure_open_period(&mut tx, &client.company_id, body.clearing_date).await?;
        let partner_gl = if partner_type == "CUSTOMER" {
            "131"
        } else {
            "331"
        };
        let mut lines = Vec::new();
        if fx_gain_515 > Decimal::ZERO {
            lines.push(VoucherLineInput {
                account_code: partner_gl.to_string(),
                debit: fx_gain_515,
                credit: Decimal::ZERO,
            });
            lines.push(VoucherLineInput {
                account_code: "515".to_string(),
                debit: Decimal::ZERO,
                credit: fx_gain_515,
            });
        }
        if fx_loss_635 > Decimal::ZERO {
            lines.push(VoucherLineInput {
                account_code: "635".to_string(),
                debit: fx_loss_635,
                credit: Decimal::ZERO,
            });
            lines.push(VoucherLineInput {
                account_code: partner_gl.to_string(),
                debit: Decimal::ZERO,
                credit: fx_loss_635,
            });
        }
        let fx_idem = format!("clr-fx-{idem_key}");
        let (v, _) = post_voucher_in_tx(
            &client.pool,
            &mut tx,
            &client.company_id,
            user.user_id,
            body.clearing_date,
            &format!("Chênh lệch tỷ giá cấn trừ công nợ {partner_gl}"),
            &fx_idem,
            &lines,
        )
        .await?;
        fx_voucher_id = Some(v.id);

        // Mirror FX realization on ar_ap_ledger so subledger stays reconciled with GL 131/331.
        let net_fx_signed = if partner_type == "CUSTOMER" {
            fx_gain_515 - fx_loss_635
        } else {
            fx_loss_635 - fx_gain_515
        };
        if net_fx_signed != Decimal::ZERO {
            let (fx_dir, fx_amt) = if net_fx_signed > Decimal::ZERO {
                ("INCREASE", net_fx_signed)
            } else {
                ("DECREASE", -net_fx_signed)
            };
            sqlx::query(
                "INSERT INTO ar_ap_ledger (
                     company_id, partner_type, partner_id, voucher_id, posting_date,
                     amount, direction, currency_code, foreign_amount, exchange_rate
                 )
                 VALUES ($1, $2, $3, $4, $5, $6, $7, 'VND', NULL, 1)",
            )
            .bind(&client.company_id)
            .bind(partner_type)
            .bind(body.partner_id)
            .bind(v.id)
            .bind(body.clearing_date)
            .bind(fx_amt)
            .bind(fx_dir)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        }
    }

    // Insert clearing run with 23505 idempotency check (rollback + re-query on pool).
    let insert_run = sqlx::query_scalar::<_, i64>(
        "INSERT INTO ar_ap_clearing_runs
            (company_id, idempotency_key, partner_type, partner_id, clearing_date, currency_code,
             total_cleared_vnd, fx_gain_515, fx_loss_635, fx_voucher_id, payload_hash, created_by)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
         RETURNING id",
    )
    .bind(&client.company_id)
    .bind(&idem_key)
    .bind(partner_type)
    .bind(body.partner_id)
    .bind(body.clearing_date)
    .bind(&currency)
    .bind(total_cleared_vnd)
    .bind(fx_gain_515)
    .bind(fx_loss_635)
    .bind(fx_voucher_id)
    .bind(&payload_hash)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await;

    let clearing_run_id = match insert_run {
        Ok(id) => id,
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            let _ = tx.rollback().await;
            let existing = sqlx::query_as::<_, (i64, String, Decimal, Decimal, Decimal, Option<i64>)>(
                "SELECT id, payload_hash, total_cleared_vnd, fx_gain_515, fx_loss_635, fx_voucher_id
                 FROM ar_ap_clearing_runs
                 WHERE company_id = $1 AND idempotency_key = $2",
            )
            .bind(&client.company_id)
            .bind(&idem_key)
            .fetch_optional(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

            if let Some((id, existing_hash, total_vnd, g515, l635, fx_vid)) = existing {
                if existing_hash != payload_hash {
                    return Err(ApiError::Conflict(
                        "idempotency_key already used with a different clearing payload"
                            .to_string(),
                    ));
                }
                return Ok(HttpResponse::Ok().json(ClearDebtResponse {
                    clearing_run_id: id,
                    partner_type: partner_type.to_string(),
                    partner_id: body.partner_id,
                    total_cleared_vnd: total_vnd,
                    fx_gain_515: g515,
                    fx_loss_635: l635,
                    fx_voucher_id: fx_vid,
                    cleared_count: body.items.len(),
                    replayed: true,
                }));
            }
            return Err(ApiError::Conflict(
                "concurrent idempotency_key conflict".to_string(),
            ));
        }
        Err(e) => return Err(ApiError::Internal(e.to_string())),
    };

    for p in &planned {
        sqlx::query(
            "INSERT INTO ar_ap_allocations
                (company_id, partner_type, partner_id, invoice_voucher_id, settlement_voucher_id, amount, foreign_amount, realized_fx_diff)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(&client.company_id)
        .bind(partner_type)
        .bind(body.partner_id)
        .bind(p.invoice_voucher_id)
        .bind(p.settlement_voucher_id)
        .bind(p.booked_vnd)
        .bind(p.foreign_amount)
        .bind(p.realized_fx_diff)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'CLEAR_AR_AP', 'AR_AP_CLEARING', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(clearing_run_id.to_string())
    .bind(
        serde_json::json!({
            "partner_type": partner_type,
            "partner_id": body.partner_id,
            "currency_code": currency,
            "total_cleared_vnd": total_cleared_vnd,
            "fx_gain_515": fx_gain_515,
            "fx_loss_635": fx_loss_635,
            "pairs": planned.len(),
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(ClearDebtResponse {
        clearing_run_id,
        partner_type: partner_type.to_string(),
        partner_id: body.partner_id,
        total_cleared_vnd,
        fx_gain_515,
        fx_loss_635,
        fx_voucher_id,
        cleared_count: planned.len(),
        replayed: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_clear_request_rejects_empty_zero_and_duplicate_pairs() {
        let base = ClearDebtRequest {
            partner_type: "SUPPLIER".to_string(),
            partner_id: 1,
            clearing_date: NaiveDate::from_ymd_opt(2026, 12, 30).unwrap(),
            currency_code: Some("VND".to_string()),
            idempotency_key: "clr-1".to_string(),
            items: vec![],
        };
        assert!(validate_clear_request(&base).is_err());

        let zero_amt = ClearDebtRequest {
            items: vec![ClearDebtItem {
                settlement_voucher_id: 10,
                invoice_voucher_id: 20,
                amount: Decimal::ZERO,
                foreign_amount: None,
            }],
            ..base
        };
        assert!(validate_clear_request(&zero_amt).is_err());

        let dup_pair = ClearDebtRequest {
            partner_type: "SUPPLIER".to_string(),
            partner_id: 1,
            clearing_date: NaiveDate::from_ymd_opt(2026, 12, 30).unwrap(),
            currency_code: Some("VND".to_string()),
            idempotency_key: "clr-2".to_string(),
            items: vec![
                ClearDebtItem {
                    settlement_voucher_id: 10,
                    invoice_voucher_id: 20,
                    amount: Decimal::new(50, 0),
                    foreign_amount: None,
                },
                ClearDebtItem {
                    settlement_voucher_id: 10,
                    invoice_voucher_id: 20,
                    amount: Decimal::new(25, 0),
                    foreign_amount: None,
                },
            ],
        };
        assert!(validate_clear_request(&dup_pair).is_err());
    }

    #[test]
    fn payload_hash_is_order_independent_for_items() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
        let a = ClearDebtItem {
            settlement_voucher_id: 1,
            invoice_voucher_id: 10,
            amount: Decimal::new(100, 0),
            foreign_amount: None,
        };
        let b = ClearDebtItem {
            settlement_voucher_id: 2,
            invoice_voucher_id: 20,
            amount: Decimal::new(200, 0),
            foreign_amount: None,
        };
        let h1 = compute_payload_hash("SUPPLIER", 5, d, "VND", &[a.clone(), b.clone()]);
        let h2 = compute_payload_hash("SUPPLIER", 5, d, "VND", &[b, a]);
        assert_eq!(h1, h2);
    }
}
