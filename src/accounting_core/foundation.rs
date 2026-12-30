//! Accounting Foundation: company profile, Chart of Accounts, and accounting periods.

use crate::{
    accounting_core::{context::ActiveClient, period_closing::evaluate_period_health_check},
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Validates `normal_balance` (`DEBIT`, `CREDIT`, or `BOTH`).
pub fn validate_normal_balance(val: &str) -> Result<&str, ApiError> {
    match val {
        "DEBIT" | "CREDIT" | "BOTH" => Ok(val),
        _ => Err(ApiError::UnprocessableEntity(
            "normal_balance must be DEBIT, CREDIT, or BOTH".to_string(),
        )),
    }
}

/// Validates that `start_date <= end_date`.
pub fn validate_period_dates(start: NaiveDate, end: NaiveDate) -> Result<(), ApiError> {
    if start <= end {
        Ok(())
    } else {
        Err(ApiError::UnprocessableEntity(
            "start_date must be <= end_date".to_string(),
        ))
    }
}

/// Returns core statutory accounts for `TT99_2025` (delegates to `coa_seed`).
pub fn default_coa_seed() -> Vec<(&'static str, &'static str, &'static str)> {
    default_coa_seed_for_regime("TT99_2025")
}

/// Returns the statutory Chart of Accounts filtered for the company's accounting regime
/// (`TT99_2025` vs `TT133_2016`), delegating to `coa_seed::full_coa_seed_for_regime`.
pub fn default_coa_seed_for_regime(
    regime_code: &str,
) -> Vec<(&'static str, &'static str, &'static str)> {
    crate::accounting_core::coa_seed::full_coa_seed_for_regime(regime_code)
        .into_iter()
        .map(|e| (e.account_code, e.name_vi, e.normal_balance))
        .collect()
}

/// Company profile DTO.
#[derive(Debug, Serialize)]
pub struct CompanyProfileDto {
    /// Tax Code (MST).
    pub company_id: String,
    /// Legal name.
    pub legal_name: String,
    /// Applicable accounting regime (`TT99_2025` | `TT133_2016`).
    pub regime_code: String,
    /// Fiscal year start month (`1..=12`).
    pub fiscal_year_start_month: i16,
    /// Functional currency (`VND`).
    pub functional_currency: String,
    /// Statutory minimum wage region (`1..=4`).
    pub wage_region: i16,
}

/// Returns the active client's `company_profile`.
#[get("/api/v1/accounting/company")]
pub async fn get_company_profile(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let row = sqlx::query_as::<_, (String, String, String, i16, String, i16)>(
        "SELECT company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency, wage_region
         FROM company_profile WHERE company_id = $1",
    )
    .bind(&client.company_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (
        company_id,
        legal_name,
        regime_code,
        fiscal_year_start_month,
        functional_currency,
        wage_region,
    ) = row.ok_or_else(|| ApiError::NotFound("company_profile not initialized".to_string()))?;

    Ok(HttpResponse::Ok().json(CompanyProfileDto {
        company_id,
        legal_name,
        regime_code,
        fiscal_year_start_month,
        functional_currency,
        wage_region,
    }))
}

pub use crate::accounting_core::coa::{
    AccountDto, UpsertAccountRequest, delete_account, list_accounts, patch_account, seed_accounts,
    upsert_account,
};

/// Accounting period DTO.
#[derive(Debug, Serialize)]
pub struct PeriodDto {
    /// Period code (e.g. `2026-01`).
    pub period_code: String,
    /// Period start date.
    pub start_date: NaiveDate,
    /// Period end date.
    pub end_date: NaiveDate,
    /// Whether the period is closed.
    pub is_closed: bool,
    /// Timestamp when the period was closed, if closed.
    pub closed_at: Option<DateTime<Utc>>,
    /// Actor user ID who closed the period, if closed.
    pub closed_by: Option<i64>,
}

/// Lists all accounting periods for the active client.
#[get("/api/v1/accounting/periods")]
pub async fn list_periods(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<
        _,
        (
            String,
            NaiveDate,
            NaiveDate,
            bool,
            Option<DateTime<Utc>>,
            Option<i64>,
        ),
    >(
        "SELECT period_code, start_date, end_date, is_closed, closed_at, closed_by
         FROM accounting_periods WHERE company_id = $1 ORDER BY start_date",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let periods: Vec<PeriodDto> = rows
        .into_iter()
        .map(
            |(period_code, start_date, end_date, is_closed, closed_at, closed_by)| PeriodDto {
                period_code,
                start_date,
                end_date,
                is_closed,
                closed_at,
                closed_by,
            },
        )
        .collect();

    Ok(HttpResponse::Ok().json(periods))
}

/// Request payload to create an accounting period.
#[derive(Debug, Deserialize)]
pub struct CreatePeriodRequest {
    /// Period code (e.g. `2026-01`).
    pub period_code: String,
    /// Start date (`YYYY-MM-DD`).
    pub start_date: NaiveDate,
    /// End date (`YYYY-MM-DD`).
    pub end_date: NaiveDate,
}

/// Creates a new open accounting period for the active client.
#[post("/api/v1/accounting/periods")]
pub async fn create_period(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreatePeriodRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.period_code.trim();
    if code.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "period_code must not be empty".to_string(),
        ));
    }
    validate_period_dates(body.start_date, body.end_date)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    sqlx::query(
        "INSERT INTO accounting_periods (company_id, period_code, start_date, end_date, is_closed)
         VALUES ($1, $2, $3, $4, FALSE)",
    )
    .bind(&client.company_id)
    .bind(code)
    .bind(body.start_date)
    .bind(body.end_date)
    .execute(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("period {code} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(PeriodDto {
        period_code: code.to_string(),
        start_date: body.start_date,
        end_date: body.end_date,
        is_closed: false,
        closed_at: None,
        closed_by: None,
    }))
}

/// Locks the accounting period covering `posting_date` and ensures it exists and is OPEN.
/// Returns `422 PERIOD_CLOSED` if closed, or `422` if no period covers `posting_date`.
pub async fn ensure_open_period(
    conn: &mut sqlx::PgConnection,
    company_id: &str,
    posting_date: NaiveDate,
) -> Result<String, ApiError> {
    let period_row = sqlx::query_as::<_, (String, bool)>(
        "SELECT period_code, is_closed FROM accounting_periods
         WHERE company_id = $1 AND $2 BETWEEN start_date AND end_date
         LIMIT 1 FOR UPDATE",
    )
    .bind(company_id)
    .bind(posting_date)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (period_code, is_closed) = period_row.ok_or_else(|| {
        ApiError::UnprocessableEntity("no accounting period covers posting_date".to_string())
    })?;
    if is_closed {
        return Err(ApiError::UnprocessableEntity("PERIOD_CLOSED".to_string()));
    }
    Ok(period_code)
}

/// Closes an accounting period (`is_closed = TRUE`) atomically after revalidating
/// the pre-closing health check inside the locked transaction, preserving snapshot and audit log.
#[post("/api/v1/accounting/periods/{period_code}/close")]
pub async fn close_period(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let period_code = path.into_inner();
    crate::firm::auth::require_chief_or_admin(&user)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let is_closed = sqlx::query_scalar::<_, bool>(
        "SELECT is_closed FROM accounting_periods
         WHERE company_id = $1 AND period_code = $2 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("period {period_code} not found")))?;

    if is_closed {
        return Err(ApiError::UnprocessableEntity(
            "PERIOD_ALREADY_CLOSED".to_string(),
        ));
    }

    let health_check =
        evaluate_period_health_check(&mut tx, &client.company_id, &period_code).await?;
    if health_check.blocking_count > 0 {
        let blockers: Vec<&str> = health_check
            .checks
            .iter()
            .filter(|c| {
                c.status == crate::accounting_core::period_closing::HealthCheckStatus::Blocked
            })
            .map(|c| c.code.as_str())
            .collect();
        return Err(ApiError::UnprocessableEntity(format!(
            "PERIOD_CLOSE_BLOCKED: {}",
            blockers.join(", ")
        )));
    }

    let snapshot =
        serde_json::to_value(&health_check).map_err(|e| ApiError::Internal(e.to_string()))?;

    let closed_at = sqlx::query_scalar::<_, DateTime<Utc>>(
        "UPDATE accounting_periods
         SET is_closed = TRUE, closed_at = NOW(), closed_by = $3, closing_snapshot = $4
         WHERE company_id = $1 AND period_code = $2
         RETURNING closed_at",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .bind(user.user_id)
    .bind(&snapshot)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'CLOSE_PERIOD', 'accounting_period', $3, $4)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(&period_code)
    .bind(&snapshot)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "period_code": period_code,
        "is_closed": true,
        "closed_at": closed_at,
        "closed_by": user.user_id,
        "health_check": health_check
    })))
}

/// Request payload to reopen a closed accounting period.
#[derive(Debug, Deserialize)]
pub struct ReopenPeriodRequest {
    /// Mandatory audit reason for reopening.
    pub reason: String,
}

/// Reopens a closed accounting period with mandatory reason, reversing any `911`/VAT closing
/// vouchers via `FULL_REVERSAL`, unless the fiscal year is finalized (`is_year_closed`).
#[post("/api/v1/accounting/periods/{period_code}/reopen")]
pub async fn reopen_period(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
    body: web::Json<ReopenPeriodRequest>,
) -> Result<HttpResponse, ApiError> {
    let period_code = path.into_inner();
    crate::firm::auth::require_chief_or_admin(&user)?;
    let reason = body.reason.trim();
    if reason.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "reopen reason must not be empty".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (is_closed, is_year_closed, end_date) = sqlx::query_as::<_, (bool, bool, NaiveDate)>(
        "SELECT is_closed, is_year_closed, end_date FROM accounting_periods
         WHERE company_id = $1 AND period_code = $2 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("period {period_code} not found")))?;

    if !is_closed {
        return Err(ApiError::UnprocessableEntity(
            "PERIOD_ALREADY_OPEN".to_string(),
        ));
    }
    if is_year_closed {
        return Err(ApiError::UnprocessableEntity(
            "FISCAL_YEAR_CLOSED".to_string(),
        ));
    }

    // Reopen period first so FULL_REVERSAL vouchers can post into it inside the same tx.
    sqlx::query(
        "UPDATE accounting_periods
         SET is_closed = FALSE, reopened_at = NOW(), reopened_by = $3, reopen_reason = $4
         WHERE company_id = $1 AND period_code = $2",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .bind(user.user_id)
    .bind(reason)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let closing_vouchers = sqlx::query_as::<_, (i64, String)>(
        "SELECT id, voucher_number FROM vouchers
         WHERE company_id = $1 AND period_code = $2 AND status = 'POSTED'
           AND (idempotency_key LIKE 'close-911-%' OR idempotency_key LIKE 'vat-net-%')
         ORDER BY id",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut reversed_ids = Vec::new();
    for (orig_id, orig_num) in closing_vouchers {
        let orig_lines =
            sqlx::query_as::<_, (String, rust_decimal::Decimal, rust_decimal::Decimal)>(
                "SELECT account_code, debit, credit FROM voucher_lines
             WHERE company_id = $1 AND voucher_id = $2 ORDER BY line_no",
            )
            .bind(&client.company_id)
            .bind(orig_id)
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

        let contra_lines: Vec<crate::accounting_core::VoucherLineInput> = orig_lines
            .into_iter()
            .map(|(acc, d, c)| crate::accounting_core::VoucherLineInput {
                account_code: acc,
                debit: c,
                credit: d,
            })
            .collect();

        let rev_count = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM vouchers WHERE company_id = $1 AND period_code = $2",
        )
        .bind(&client.company_id)
        .bind(&period_code)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        let rev_num = crate::accounting_core::vouchers::format_voucher_number(
            end_date,
            (rev_count + 1) as u64,
        );
        let rev_idem = format!(
            "reopen-rev-{orig_id}-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        );
        let rev_desc = format!("Hủy kết chuyển khi mở lại kỳ {period_code} ({orig_num}): {reason}");

        let rev_id = sqlx::query_scalar::<_, i64>(
            "INSERT INTO vouchers (company_id, voucher_number, posting_date, period_code, description, status, idempotency_key, created_by, reversal_of_voucher_id, correction_type)
             VALUES ($1, $2, $3, $4, $5, 'POSTED', $6, $7, $8, 'FULL_REVERSAL')
             RETURNING id",
        )
        .bind(&client.company_id)
        .bind(&rev_num)
        .bind(end_date)
        .bind(&period_code)
        .bind(&rev_desc)
        .bind(&rev_idem)
        .bind(user.user_id)
        .bind(orig_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        for (idx, line) in contra_lines.iter().enumerate() {
            sqlx::query(
                "INSERT INTO voucher_lines (voucher_id, company_id, line_no, account_code, debit, credit)
                 VALUES ($1, $2, $3, $4, $5, $6)",
            )
            .bind(rev_id)
            .bind(&client.company_id)
            .bind((idx + 1) as i32)
            .bind(&line.account_code)
            .bind(line.debit)
            .bind(line.credit)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        }

        sqlx::query("UPDATE vouchers SET status = 'REVERSED' WHERE company_id = $1 AND id = $2")
            .bind(&client.company_id)
            .bind(orig_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

        reversed_ids.push(orig_id);
    }

    let details = serde_json::json!({
        "reason": reason,
        "reversed_vouchers": reversed_ids
    });
    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'REOPEN_PERIOD', 'accounting_period', $3, $4)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(&period_code)
    .bind(&details)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "period_code": period_code,
        "is_closed": false,
        "reversed_vouchers": reversed_ids
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_balance_validation() {
        assert_eq!(validate_normal_balance("DEBIT").unwrap(), "DEBIT");
        assert_eq!(validate_normal_balance("CREDIT").unwrap(), "CREDIT");
        assert_eq!(validate_normal_balance("BOTH").unwrap(), "BOTH");
        assert!(validate_normal_balance("OTHER").is_err());
    }

    #[test]
    fn period_date_validation() {
        let d1 = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let d2 = NaiveDate::from_ymd_opt(2026, 1, 31).unwrap();
        assert!(validate_period_dates(d1, d2).is_ok());
        assert!(validate_period_dates(d1, d1).is_ok());
        assert!(validate_period_dates(d2, d1).is_err());
    }

    #[test]
    fn default_coa_seed_has_core_accounts() {
        let seed = default_coa_seed();
        for code in [
            "1111", "154", "211", "214", "3334", "334", "413", "4211", "4212", "5111", "621",
            "8211", "911",
        ] {
            assert!(
                seed.iter().any(|(c, _, _)| *c == code),
                "missing statutory account {code}"
            );
        }
    }

    #[test]
    fn coa_seed_respects_tt133_regime() {
        let tt133 = default_coa_seed_for_regime("TT133_2016");
        assert!(!tt133.iter().any(|(c, _, _)| *c == "621"));
        assert!(!tt133.iter().any(|(c, _, _)| *c == "641"));
        assert!(!tt133.iter().any(|(c, _, _)| *c == "521"));
        assert!(tt133.iter().any(|(c, _, _)| *c == "6421"));
        assert!(tt133.iter().any(|(c, _, _)| *c == "6422"));
    }
}
