//! Monthly fixed-asset depreciation execution and per-asset depreciation schedule queries.

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        vouchers::post_voucher_in_tx,
    },
    assets::{PeriodRunRequest, PeriodRunResponse, compute_monthly_charge},
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::BTreeMap;

/// Query filter for `GET /api/v1/assets/depreciation-schedule`.
#[derive(Debug, Deserialize)]
pub struct DepreciationScheduleQuery {
    /// Optional accounting period (`YYYY-MM`); when omitted returns all periods newest-first.
    pub period_code: Option<String>,
}

/// Per-asset monthly depreciation breakdown row.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct DepreciationScheduleLineDto {
    /// Line ID.
    pub id: i64,
    /// Parent depreciation run ID.
    pub run_id: i64,
    /// Fixed asset ID.
    pub asset_id: i64,
    /// Asset code.
    pub asset_code: String,
    /// Asset name.
    pub asset_name: String,
    /// Asset original historical cost.
    pub original_cost: Decimal,
    /// Accounting period (`YYYY-MM`).
    pub period_code: String,
    /// Expense GL account snapshot.
    pub expense_account: String,
    /// Opening accumulated depreciation before this period.
    pub opening_accumulated: Decimal,
    /// Depreciation charge posted in this period.
    pub depreciation_amount: Decimal,
    /// Closing accumulated depreciation after this period.
    pub closing_accumulated: Decimal,
    /// Remaining net book value after this period.
    pub remaining_nbv: Decimal,
    /// Linked GL voucher ID.
    pub voucher_id: Option<i64>,
    /// Linked GL voucher number.
    pub voucher_number: Option<String>,
}

struct PendingAssetDepLine {
    asset_id: i64,
    expense_account: String,
    opening_accumulated: Decimal,
    depreciation_amount: Decimal,
    closing_accumulated: Decimal,
    remaining_nbv: Decimal,
}

/// Lists per-asset depreciation schedule lines, optionally filtered by `period_code`.
#[get("/api/v1/assets/depreciation-schedule")]
pub async fn list_depreciation_schedule(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<DepreciationScheduleQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let period_filter = query
        .period_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let rows = match period_filter {
        Some(period) => sqlx::query_as::<_, DepreciationScheduleLineDto>(
            "SELECT l.id, l.run_id, l.asset_id, a.code AS asset_code, a.name AS asset_name,
                    a.original_cost, l.period_code, l.expense_account,
                    l.opening_accumulated, l.depreciation_amount, l.closing_accumulated,
                    l.remaining_nbv, r.voucher_id, v.voucher_number
             FROM asset_depreciation_lines l
             JOIN fixed_assets a ON a.company_id = l.company_id AND a.id = l.asset_id
             JOIN asset_depreciation_runs r ON r.company_id = l.company_id AND r.id = l.run_id
             LEFT JOIN vouchers v ON v.company_id = r.company_id AND v.id = r.voucher_id
             WHERE l.company_id = $1 AND l.period_code = $2
             ORDER BY a.code ASC",
        )
        .bind(&client.company_id)
        .bind(period)
        .fetch_all(&client.pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?,
        None => sqlx::query_as::<_, DepreciationScheduleLineDto>(
            "SELECT l.id, l.run_id, l.asset_id, a.code AS asset_code, a.name AS asset_name,
                    a.original_cost, l.period_code, l.expense_account,
                    l.opening_accumulated, l.depreciation_amount, l.closing_accumulated,
                    l.remaining_nbv, r.voucher_id, v.voucher_number
             FROM asset_depreciation_lines l
             JOIN fixed_assets a ON a.company_id = l.company_id AND a.id = l.asset_id
             JOIN asset_depreciation_runs r ON r.company_id = l.company_id AND r.id = l.run_id
             LEFT JOIN vouchers v ON v.company_id = r.company_id AND v.id = r.voucher_id
             WHERE l.company_id = $1
             ORDER BY l.period_code DESC, a.code ASC",
        )
        .bind(&client.company_id)
        .fetch_all(&client.pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?,
    };

    Ok(HttpResponse::Ok().json(rows))
}

/// Runs idempotent monthly fixed-asset depreciation for a period (`Dr expense / Cr 214`) and records per-asset lines.
#[post("/api/v1/assets/depreciate-period")]
pub async fn depreciate_period(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<PeriodRunRequest>,
) -> Result<HttpResponse, ApiError> {
    let period_code = body.period_code.trim();
    let key = body.idempotency_key.trim();
    if period_code.is_empty() || key.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "period_code and idempotency_key must not be empty".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let period_end: NaiveDate = sqlx::query_scalar(
        "SELECT end_date FROM accounting_periods WHERE company_id = $1 AND period_code = $2 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(period_code)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("period {period_code} not found")))?;

    if let Some((voucher_id, total_amount, existing_key)) =
        sqlx::query_as::<_, (Option<i64>, Decimal, String)>(
            "SELECT voucher_id, total_amount, idempotency_key
             FROM asset_depreciation_runs
             WHERE company_id = $1 AND period_code = $2",
        )
        .bind(&client.company_id)
        .bind(period_code)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        let _ = tx.rollback().await;
        if existing_key != key {
            return Err(ApiError::Conflict(format!(
                "depreciation for period {period_code} already ran with a different idempotency_key"
            )));
        }
        return Ok(HttpResponse::Ok().json(PeriodRunResponse {
            period_code: period_code.to_string(),
            total_amount,
            voucher_id,
            item_count: 0,
            replayed: true,
        }));
    }

    ensure_open_period(&mut tx, &client.company_id, period_end).await?;

    let assets = sqlx::query_as::<_, (i64, String, String, Decimal, Decimal, Decimal, i32)>(
        "SELECT id, accum_account, expense_account, original_cost, accumulated_depreciation, remaining_nbv, useful_life_months
         FROM fixed_assets
         WHERE company_id = $1 AND is_active = TRUE AND start_date <= $2 AND remaining_nbv > 0
         ORDER BY id ASC
         FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(period_end)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut grouped: BTreeMap<(String, String), Decimal> = BTreeMap::new();
    let mut pending_lines = Vec::new();
    let mut total_amount = Decimal::ZERO;

    for (id, accum_acc, exp_acc, orig_cost, opening_accum, rem_nbv, life_months) in assets {
        let charge = compute_monthly_charge(orig_cost, life_months, rem_nbv);
        if charge <= Decimal::ZERO {
            continue;
        }
        sqlx::query(
            "UPDATE fixed_assets
             SET accumulated_depreciation = accumulated_depreciation + $1
             WHERE company_id = $2 AND id = $3",
        )
        .bind(charge)
        .bind(&client.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        pending_lines.push(PendingAssetDepLine {
            asset_id: id,
            expense_account: exp_acc.clone(),
            opening_accumulated: opening_accum,
            depreciation_amount: charge,
            closing_accumulated: opening_accum + charge,
            remaining_nbv: rem_nbv - charge,
        });
        *grouped.entry((exp_acc, accum_acc)).or_insert(Decimal::ZERO) += charge;
        total_amount += charge;
    }

    let item_count = pending_lines.len();
    let voucher_id = if total_amount > Decimal::ZERO {
        let mut lines = Vec::new();
        for ((exp_acc, accum_acc), amt) in grouped {
            lines.push(VoucherLineInput {
                account_code: exp_acc,
                debit: amt,
                credit: Decimal::ZERO,
            });
            lines.push(VoucherLineInput {
                account_code: accum_acc,
                debit: Decimal::ZERO,
                credit: amt,
            });
        }
        let (voucher, _) = post_voucher_in_tx(
            &client.pool,
            &mut tx,
            &client.company_id,
            user.user_id,
            period_end,
            &format!("Khấu hao TSCĐ kỳ {period_code}"),
            &body.idempotency_key,
            &lines,
        )
        .await?;
        Some(voucher.id)
    } else {
        None
    };

    let run_id: i64 = sqlx::query_scalar(
        "INSERT INTO asset_depreciation_runs (company_id, period_code, voucher_id, total_amount, idempotency_key)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id",
    )
    .bind(&client.company_id)
    .bind(period_code)
    .bind(voucher_id)
    .bind(total_amount)
    .bind(key)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    for line in pending_lines {
        sqlx::query(
            "INSERT INTO asset_depreciation_lines
                (company_id, run_id, asset_id, period_code, expense_account,
                 opening_accumulated, depreciation_amount, closing_accumulated, remaining_nbv)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(&client.company_id)
        .bind(run_id)
        .bind(line.asset_id)
        .bind(period_code)
        .bind(&line.expense_account)
        .bind(line.opening_accumulated)
        .bind(line.depreciation_amount)
        .bind(line.closing_accumulated)
        .bind(line.remaining_nbv)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(PeriodRunResponse {
        period_code: period_code.to_string(),
        total_amount,
        voucher_id,
        item_count,
        replayed: false,
    }))
}
