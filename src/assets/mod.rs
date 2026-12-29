//! Fixed Assets (`211`/`214`) and Prepaid Expenses (`242`) with idempotent monthly depreciation/amortization (Chặn 2B).

pub mod disposal;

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
use std::collections::BTreeMap;

/// Fixed Asset (TSCĐ) DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct FixedAssetDto {
    /// Internal ID.
    pub id: i64,
    /// Asset code.
    pub code: String,
    /// Asset name.
    pub name: String,
    /// Asset GL account (`211`, `212`, `213`).
    pub asset_account: String,
    /// Accumulated depreciation GL account (`214`).
    pub accum_account: String,
    /// Depreciation expense GL account (`627`, `641`, `642`).
    pub expense_account: String,
    /// Original historical cost.
    pub original_cost: Decimal,
    /// Accumulated depreciation to date.
    pub accumulated_depreciation: Decimal,
    /// Remaining net book value (`original_cost - accumulated_depreciation`).
    pub remaining_nbv: Decimal,
    /// Useful life in months.
    pub useful_life_months: i32,
    /// Depreciation start date.
    pub start_date: NaiveDate,
    /// Active flag.
    pub is_active: bool,
}

/// Request payload to register a Fixed Asset.
#[derive(Debug, Deserialize)]
pub struct CreateFixedAssetRequest {
    /// Unique asset code within the client.
    pub code: String,
    /// Asset name.
    pub name: String,
    /// Asset GL account (defaults to `211`).
    #[serde(default)]
    pub asset_account: Option<String>,
    /// Accumulated depreciation account (defaults to `214`).
    #[serde(default)]
    pub accum_account: Option<String>,
    /// Expense account (defaults to `642`).
    #[serde(default)]
    pub expense_account: Option<String>,
    /// Original cost (`> 0`).
    pub original_cost: Decimal,
    /// Useful life in months (`> 0`).
    pub useful_life_months: i32,
    /// Depreciation start date (`YYYY-MM-DD`).
    pub start_date: NaiveDate,
}

/// Prepaid Expense (Chi phí trả trước `242`) DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PrepaidExpenseDto {
    /// Internal ID.
    pub id: i64,
    /// Prepaid item code.
    pub code: String,
    /// Prepaid item name.
    pub name: String,
    /// Prepaid GL account (`242`).
    pub prepaid_account: String,
    /// Expense GL account (`627`, `641`, `642`).
    pub expense_account: String,
    /// Total prepaid amount.
    pub total_amount: Decimal,
    /// Amortized amount to date.
    pub amortized_amount: Decimal,
    /// Remaining unamortized balance (`total_amount - amortized_amount`).
    pub remaining_amount: Decimal,
    /// Useful life in months.
    pub useful_life_months: i32,
    /// Amortization start date.
    pub start_date: NaiveDate,
    /// Active flag.
    pub is_active: bool,
}

/// Request payload to register a Prepaid Expense (`242`).
#[derive(Debug, Deserialize)]
pub struct CreatePrepaidExpenseRequest {
    /// Unique code within the client.
    pub code: String,
    /// Name.
    pub name: String,
    /// Prepaid GL account (defaults to `242`).
    #[serde(default)]
    pub prepaid_account: Option<String>,
    /// Expense GL account (defaults to `642`).
    #[serde(default)]
    pub expense_account: Option<String>,
    /// Total prepaid amount (`> 0`).
    pub total_amount: Decimal,
    /// Useful life in months (`> 0`).
    pub useful_life_months: i32,
    /// Start date (`YYYY-MM-DD`).
    pub start_date: NaiveDate,
}

/// Request payload to run monthly depreciation or amortization for a period.
#[derive(Debug, Deserialize)]
pub struct PeriodRunRequest {
    /// Accounting period code (e.g. `2026-01`).
    pub period_code: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
}

/// Response DTO for a monthly depreciation or amortization run.
#[derive(Debug, Serialize)]
pub struct PeriodRunResponse {
    /// Period code.
    pub period_code: String,
    /// Total amount posted in the run.
    pub total_amount: Decimal,
    /// Posted GL voucher ID (`None` if zero active items needed posting).
    pub voucher_id: Option<i64>,
    /// Number of assets/prepaids processed.
    pub item_count: usize,
    /// Whether this was an idempotent replay.
    pub replayed: bool,
}

/// Straight-line monthly charge capped at remaining NBV/balance (TT 45/2013/TT-BTC & TT 99/2025/TT-BTC).
pub fn compute_monthly_charge(
    total_cost: Decimal,
    useful_life_months: i32,
    remaining_balance: Decimal,
) -> Decimal {
    if total_cost <= Decimal::ZERO || useful_life_months <= 0 || remaining_balance <= Decimal::ZERO
    {
        return Decimal::ZERO;
    }
    let monthly = (total_cost / Decimal::from(useful_life_months)).round_dp(0);
    if monthly > remaining_balance {
        remaining_balance
    } else {
        monthly
    }
}

/// Lists all fixed assets for the active client.
#[get("/api/v1/assets/fixed-assets")]
pub async fn list_fixed_assets(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, FixedAssetDto>(
        "SELECT id, code, name, asset_account, accum_account, expense_account,
                original_cost, accumulated_depreciation, remaining_nbv,
                useful_life_months, start_date, is_active
         FROM fixed_assets
         WHERE company_id = $1
         ORDER BY code ASC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Registers a fixed asset (`211`/`214`).
#[post("/api/v1/assets/fixed-assets")]
pub async fn create_fixed_asset(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateFixedAssetRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim().to_uppercase();
    let name = body.name.trim();
    if code.is_empty() || name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "asset code and name must not be empty".to_string(),
        ));
    }
    if body.original_cost <= Decimal::ZERO || body.useful_life_months <= 0 {
        return Err(ApiError::UnprocessableEntity(
            "original_cost and useful_life_months must be > 0".to_string(),
        ));
    }

    let asset_account = body
        .asset_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("211");
    let accum_account = body
        .accum_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("214");
    let expense_account = body
        .expense_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("642");

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let row = sqlx::query_as::<_, FixedAssetDto>(
        "INSERT INTO fixed_assets (company_id, code, name, asset_account, accum_account, expense_account, original_cost, useful_life_months, start_date)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING id, code, name, asset_account, accum_account, expense_account,
                   original_cost, accumulated_depreciation, remaining_nbv,
                   useful_life_months, start_date, is_active",
    )
    .bind(&client.company_id)
    .bind(&code)
    .bind(name)
    .bind(asset_account)
    .bind(accum_account)
    .bind(expense_account)
    .bind(body.original_cost)
    .bind(body.useful_life_months)
    .bind(body.start_date)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("fixed asset code '{code}' already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(row))
}

/// Runs idempotent monthly fixed-asset depreciation for a period (`Dr expense / Cr 214`).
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

    let assets = sqlx::query_as::<_, (i64, String, String, Decimal, Decimal, i32)>(
        "SELECT id, accum_account, expense_account, original_cost, remaining_nbv, useful_life_months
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
    let mut total_amount = Decimal::ZERO;
    let mut item_count = 0usize;

    for (id, accum_acc, exp_acc, orig_cost, rem_nbv, life_months) in assets {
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

        *grouped.entry((exp_acc, accum_acc)).or_insert(Decimal::ZERO) += charge;
        total_amount += charge;
        item_count += 1;
    }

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

    sqlx::query(
        "INSERT INTO asset_depreciation_runs (company_id, period_code, voucher_id, total_amount, idempotency_key)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(&client.company_id)
    .bind(period_code)
    .bind(voucher_id)
    .bind(total_amount)
    .bind(key)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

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

/// Lists all prepaid expenses (`242`) for the active client.
#[get("/api/v1/assets/prepaid")]
pub async fn list_prepaid_expenses(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, PrepaidExpenseDto>(
        "SELECT id, code, name, prepaid_account, expense_account,
                total_amount, amortized_amount, remaining_amount,
                useful_life_months, start_date, is_active
         FROM prepaid_expenses
         WHERE company_id = $1
         ORDER BY code ASC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Registers a prepaid expense (`242`).
#[post("/api/v1/assets/prepaid")]
pub async fn create_prepaid_expense(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreatePrepaidExpenseRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim().to_uppercase();
    let name = body.name.trim();
    if code.is_empty() || name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "prepaid code and name must not be empty".to_string(),
        ));
    }
    if body.total_amount <= Decimal::ZERO || body.useful_life_months <= 0 {
        return Err(ApiError::UnprocessableEntity(
            "total_amount and useful_life_months must be > 0".to_string(),
        ));
    }

    let prepaid_account = body
        .prepaid_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("242");
    let expense_account = body
        .expense_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("642");

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let row = sqlx::query_as::<_, PrepaidExpenseDto>(
        "INSERT INTO prepaid_expenses (company_id, code, name, prepaid_account, expense_account, total_amount, useful_life_months, start_date)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id, code, name, prepaid_account, expense_account,
                   total_amount, amortized_amount, remaining_amount,
                   useful_life_months, start_date, is_active",
    )
    .bind(&client.company_id)
    .bind(&code)
    .bind(name)
    .bind(prepaid_account)
    .bind(expense_account)
    .bind(body.total_amount)
    .bind(body.useful_life_months)
    .bind(body.start_date)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("prepaid code '{code}' already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(row))
}

/// Runs idempotent monthly prepaid-expense amortization (`Dr expense / Cr 242`).
#[post("/api/v1/assets/amortize-period")]
pub async fn amortize_period(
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
             FROM prepaid_amortization_runs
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
                "amortization for period {period_code} already ran with a different idempotency_key"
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

    let items = sqlx::query_as::<_, (i64, String, String, Decimal, Decimal, i32)>(
        "SELECT id, prepaid_account, expense_account, total_amount, remaining_amount, useful_life_months
         FROM prepaid_expenses
         WHERE company_id = $1 AND is_active = TRUE AND start_date <= $2 AND remaining_amount > 0
         ORDER BY id ASC
         FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(period_end)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut grouped: BTreeMap<(String, String), Decimal> = BTreeMap::new();
    let mut total_amount = Decimal::ZERO;
    let mut item_count = 0usize;

    for (id, prepaid_acc, exp_acc, total_amt, rem_amt, life_months) in items {
        let charge = compute_monthly_charge(total_amt, life_months, rem_amt);
        if charge <= Decimal::ZERO {
            continue;
        }
        sqlx::query(
            "UPDATE prepaid_expenses
             SET amortized_amount = amortized_amount + $1
             WHERE company_id = $2 AND id = $3",
        )
        .bind(charge)
        .bind(&client.company_id)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        *grouped
            .entry((exp_acc, prepaid_acc))
            .or_insert(Decimal::ZERO) += charge;
        total_amount += charge;
        item_count += 1;
    }

    let voucher_id = if total_amount > Decimal::ZERO {
        let mut lines = Vec::new();
        for ((exp_acc, prepaid_acc), amt) in grouped {
            lines.push(VoucherLineInput {
                account_code: exp_acc,
                debit: amt,
                credit: Decimal::ZERO,
            });
            lines.push(VoucherLineInput {
                account_code: prepaid_acc,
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
            &format!("Phân bổ chi phí trả trước kỳ {period_code}"),
            &body.idempotency_key,
            &lines,
        )
        .await?;
        Some(voucher.id)
    } else {
        None
    };

    sqlx::query(
        "INSERT INTO prepaid_amortization_runs (company_id, period_code, voucher_id, total_amount, idempotency_key)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(&client.company_id)
    .bind(period_code)
    .bind(voucher_id)
    .bind(total_amount)
    .bind(key)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monthly_charge_caps_at_remaining_nbv() {
        assert_eq!(
            compute_monthly_charge(Decimal::new(12_000_000, 0), 12, Decimal::new(12_000_000, 0),),
            Decimal::new(1_000_000, 0)
        );
        assert_eq!(
            compute_monthly_charge(Decimal::new(12_000_000, 0), 12, Decimal::new(400_000, 0),),
            Decimal::new(400_000, 0)
        );
        assert_eq!(
            compute_monthly_charge(Decimal::new(12_000_000, 0), 12, Decimal::ZERO),
            Decimal::ZERO
        );
    }
}
