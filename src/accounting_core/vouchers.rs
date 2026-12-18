//! Core Accounting: atomic voucher posting, voiding, listing, and GL trial balance.

use crate::{
    accounting_core::{VoucherLineInput, context::ActiveClient, validate_voucher_lines},
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

/// Formats a gapless voucher number (`JV-YYYYMM-NNNNNN`).
pub fn format_voucher_number(posting_date: NaiveDate, seq: u64) -> String {
    format!(
        "JV-{:04}{:02}-{seq:06}",
        posting_date.year(),
        posting_date.month()
    )
}

/// Request line item for posting a voucher.
#[derive(Debug, Deserialize)]
pub struct PostVoucherLineRequest {
    /// Account code in `chart_of_accounts`.
    pub account_code: String,
    /// Debit amount (`>= 0`).
    pub debit: Decimal,
    /// Credit amount (`>= 0`).
    pub credit: Decimal,
}

/// Request payload to post a balanced double-entry voucher.
#[derive(Debug, Deserialize)]
pub struct PostVoucherRequest {
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Voucher description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Journal lines (`>= 2`).
    pub lines: Vec<PostVoucherLineRequest>,
}

/// Voucher summary DTO.
#[derive(Debug, Serialize)]
pub struct VoucherDto {
    /// Internal voucher ID.
    pub id: i64,
    /// Server-assigned gapless voucher number.
    pub voucher_number: String,
    /// Posting date.
    pub posting_date: NaiveDate,
    /// Accounting period code.
    pub period_code: String,
    /// Description.
    pub description: String,
    /// `POSTED` or `VOIDED`.
    pub status: String,
}

/// Posts a balanced voucher atomically with period lock, COA check, idempotency, and audit log.
#[post("/api/v1/accounting/vouchers")]
pub async fn post_voucher(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<PostVoucherRequest>,
) -> Result<HttpResponse, ApiError> {
    let idempotency_key = body.idempotency_key.trim();
    if idempotency_key.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "idempotency_key must not be empty".to_string(),
        ));
    }

    let domain_lines: Vec<VoucherLineInput> = body
        .lines
        .iter()
        .map(|l| VoucherLineInput {
            account_code: l.account_code.trim().to_string(),
            debit: l.debit,
            credit: l.credit,
        })
        .collect();
    validate_voucher_lines(&domain_lines)
        .map_err(|e| ApiError::UnprocessableEntity(e.to_string()))?;

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // Idempotency check inside transaction
    if let Some((id, voucher_number, posting_date, period_code, description, status)) =
        sqlx::query_as::<_, (i64, String, NaiveDate, String, String, String)>(
            "SELECT id, voucher_number, posting_date, period_code, description, status
             FROM vouchers WHERE company_id = ? AND idempotency_key = ?",
        )
        .bind(&client.company_id)
        .bind(idempotency_key)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        return Ok(HttpResponse::Ok().json(VoucherDto {
            id,
            voucher_number,
            posting_date,
            period_code,
            description,
            status,
        }));
    }

    // Period lock check (FOR UPDATE serializes concurrent postings in the same period)
    let period_row = sqlx::query_as::<_, (String, bool)>(
        "SELECT period_code, is_closed FROM accounting_periods
         WHERE company_id = ? AND ? BETWEEN start_date AND end_date
         LIMIT 1 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(body.posting_date)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (period_code, is_closed) = period_row.ok_or_else(|| {
        ApiError::UnprocessableEntity("no accounting period covers posting_date".to_string())
    })?;
    if is_closed {
        return Err(ApiError::UnprocessableEntity("PERIOD_CLOSED".to_string()));
    }

    // Verify all accounts exist and are active
    for line in &domain_lines {
        let exists = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM chart_of_accounts
             WHERE company_id = ? AND account_code = ? AND is_active = TRUE",
        )
        .bind(&client.company_id)
        .bind(&line.account_code)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        if exists == 0 {
            return Err(ApiError::UnprocessableEntity(format!(
                "inactive or missing account_code: {}",
                line.account_code
            )));
        }
    }

    // Gapless sequence within period
    let count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM vouchers WHERE company_id = ? AND period_code = ? FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    let voucher_number = format_voucher_number(body.posting_date, (count + 1) as u64);

    let res = sqlx::query(
        "INSERT INTO vouchers (company_id, voucher_number, posting_date, period_code, description, status, idempotency_key, created_by)
         VALUES (?, ?, ?, ?, ?, 'POSTED', ?, ?)",
    )
    .bind(&client.company_id)
    .bind(&voucher_number)
    .bind(body.posting_date)
    .bind(&period_code)
    .bind(body.description.trim())
    .bind(idempotency_key)
    .bind(user.user_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let voucher_id = res.last_insert_id() as i64;

    for (idx, line) in domain_lines.iter().enumerate() {
        sqlx::query(
            "INSERT INTO voucher_lines (voucher_id, company_id, line_no, account_code, debit, credit)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(voucher_id)
        .bind(&client.company_id)
        .bind((idx + 1) as i32)
        .bind(&line.account_code)
        .bind(line.debit)
        .bind(line.credit)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
         VALUES (?, ?, 'CREATE_VOUCHER', 'voucher', ?)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher_id.to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(VoucherDto {
        id: voucher_id,
        voucher_number,
        posting_date: body.posting_date,
        period_code,
        description: body.description.trim().to_string(),
        status: "POSTED".to_string(),
    }))
}

/// Request payload to void a posted voucher.
#[derive(Debug, Deserialize)]
pub struct VoidVoucherRequest {
    /// Reason for voiding.
    pub reason: String,
}

/// Voids a posted voucher (non-destructive) if its period is still open.
#[post("/api/v1/accounting/vouchers/{id}/void")]
pub async fn void_voucher(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<VoidVoucherRequest>,
) -> Result<HttpResponse, ApiError> {
    let voucher_id = path.into_inner();
    let reason = body.reason.trim();
    if reason.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "void reason must not be empty".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let row = sqlx::query_as::<_, (String, bool)>(
        "SELECT v.status, p.is_closed
         FROM vouchers v
         JOIN accounting_periods p ON p.company_id = v.company_id AND p.period_code = v.period_code
         WHERE v.company_id = ? AND v.id = ? FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(voucher_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (status, is_closed) =
        row.ok_or_else(|| ApiError::NotFound(format!("voucher {voucher_id} not found")))?;

    if is_closed {
        return Err(ApiError::UnprocessableEntity(
            "CANNOT_VOID_IN_CLOSED_PERIOD".to_string(),
        ));
    }
    if status == "VOIDED" {
        return Err(ApiError::UnprocessableEntity(
            "voucher already voided".to_string(),
        ));
    }

    sqlx::query(
        "UPDATE vouchers SET status = 'VOIDED', voided_by = ?, voided_at = UTC_TIMESTAMP(), void_reason = ?
         WHERE company_id = ? AND id = ?",
    )
    .bind(user.user_id)
    .bind(reason)
    .bind(&client.company_id)
    .bind(voucher_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
         VALUES (?, ?, 'VOID_VOUCHER', 'voucher', ?)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher_id.to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "id": voucher_id,
        "status": "VOIDED"
    })))
}

/// Lists vouchers for the active client.
#[get("/api/v1/accounting/vouchers")]
pub async fn list_vouchers(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, NaiveDate, String, String, String)>(
        "SELECT id, voucher_number, posting_date, period_code, description, status
         FROM vouchers WHERE company_id = ? ORDER BY posting_date DESC, id DESC LIMIT 100",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let vouchers: Vec<VoucherDto> = rows
        .into_iter()
        .map(
            |(id, voucher_number, posting_date, period_code, description, status)| VoucherDto {
                id,
                voucher_number,
                posting_date,
                period_code,
                description,
                status,
            },
        )
        .collect();

    Ok(HttpResponse::Ok().json(vouchers))
}

/// Trial balance row DTO.
#[derive(Debug, Serialize)]
pub struct TrialBalanceRow {
    /// Account code.
    pub account_code: String,
    /// Total posted debit.
    pub total_debit: Decimal,
    /// Total posted credit.
    pub total_credit: Decimal,
}

/// Computes exact `Decimal` trial balance from `POSTED` voucher lines.
#[get("/api/v1/accounting/gl/trial-balance")]
pub async fn trial_balance(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (String, Decimal, Decimal)>(
        "SELECT l.account_code, COALESCE(SUM(l.debit), 0), COALESCE(SUM(l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id
         WHERE l.company_id = ? AND v.status = 'POSTED'
         GROUP BY l.account_code
         ORDER BY l.account_code",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let result: Vec<TrialBalanceRow> = rows
        .into_iter()
        .map(
            |(account_code, total_debit, total_credit)| TrialBalanceRow {
                account_code,
                total_debit,
                total_credit,
            },
        )
        .collect();

    Ok(HttpResponse::Ok().json(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voucher_number_format_is_gapless_and_padded() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        assert_eq!(format_voucher_number(d, 1), "JV-202612-000001");
        assert_eq!(format_voucher_number(d, 42), "JV-202612-000042");
    }
}
