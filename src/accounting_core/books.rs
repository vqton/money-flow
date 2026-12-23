//! Statutory Accounting Books: Opening Balances & General Ledger / General Journal (Luật 88/2015 Đ.24–26).

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, validate_voucher_lines,
        vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::{Datelike, NaiveDate};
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
    /// Account opening balance rows (`SUM(debit) == SUM(credit) > 0`).
    pub rows: Vec<OpeningBalanceRow>,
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

/// Posts balanced opening balances atomically as a `POSTED` voucher with `OPENING_BALANCES` audit log.
#[post("/api/v1/accounting/opening-balances")]
pub async fn post_opening_balances(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<OpeningBalancesRequest>,
) -> Result<HttpResponse, ApiError> {
    let lines = validate_opening_rows(&body.rows)?;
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
        .ok_or_else(|| {
            ApiError::UnprocessableEntity("no open accounting period for opening balances".into())
        })?,
    };

    let idem_key = body
        .idempotency_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("OPENING:{posting_date}"));

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        posting_date,
        "Số dư đầu kỳ",
        &idem_key,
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
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'OPENING_BALANCES', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(serde_json::json!({ "line_count": lines.len() }))
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "voucher": voucher,
        "replayed": false
    })))
}

/// Returns the latest posted opening-balance lines for the active client.
#[get("/api/v1/accounting/opening-balances")]
pub async fn get_opening_balances(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let voucher_id: Option<i64> = sqlx::query_scalar(
        "SELECT v.id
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

    let Some(vid) = voucher_id else {
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher_id": null,
            "rows": []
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

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "voucher_id": vid,
        "rows": items
    })))
}

/// Query parameters for General Ledger / General Journal (`Sổ cái` & `Nhật ký chung`).
#[derive(Debug, Deserialize)]
pub struct GeneralLedgerQuery {
    /// Optional account code filter (when set, computes opening & closing account balance).
    pub account_code: Option<String>,
    /// Start date inclusive (`YYYY-MM-DD`, defaults to Jan 1 of current year).
    pub from_date: Option<NaiveDate>,
    /// End date inclusive (`YYYY-MM-DD`, defaults to Dec 31 of current year).
    pub to_date: Option<NaiveDate>,
}

/// Single General Ledger / General Journal entry row.
#[derive(Debug, Serialize)]
pub struct GeneralLedgerEntryDto {
    /// Voucher ID.
    pub voucher_id: i64,
    /// Voucher number.
    pub voucher_number: String,
    /// Posting date.
    pub posting_date: NaiveDate,
    /// Period code.
    pub period_code: String,
    /// Description.
    pub description: String,
    /// Account code.
    pub account_code: String,
    /// Account Vietnamese name.
    pub account_name: String,
    /// Debit amount.
    pub debit: Decimal,
    /// Credit amount.
    pub credit: Decimal,
    /// Voucher status (`POSTED` | `REVERSED`).
    pub status: String,
}

/// Lists General Ledger (`Sổ cái`) or General Journal (`Nhật ký chung`) entries with opening & closing balances.
#[get("/api/v1/accounting/general-ledger")]
pub async fn get_general_ledger(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<GeneralLedgerQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let today = chrono::Utc::now().date_naive();
    let from_date = query
        .from_date
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap_or(NaiveDate::MIN));
    let to_date = query
        .to_date
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(today.year(), 12, 31).unwrap_or(NaiveDate::MAX));
    if from_date > to_date {
        return Err(ApiError::UnprocessableEntity(
            "from_date must be <= to_date".to_string(),
        ));
    }

    let acc_filter = query
        .account_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let (opening_debit, opening_credit) = if let Some(acc) = acc_filter {
        let net: Decimal = sqlx::query_scalar(
            "SELECT COALESCE(SUM(l.debit - l.credit), 0)
             FROM voucher_lines l
             JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
             WHERE l.company_id = $1
               AND v.status IN ('POSTED', 'REVERSED')
               AND v.posting_date < $2
               AND l.account_code = $3",
        )
        .bind(&client.company_id)
        .bind(from_date)
        .bind(acc)
        .fetch_one(&client.pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        split_debit_credit_net(net)
    } else {
        (Decimal::ZERO, Decimal::ZERO)
    };

    let rows = sqlx::query_as::<
        _,
        (
            i64,
            String,
            NaiveDate,
            String,
            String,
            String,
            String,
            Decimal,
            Decimal,
            String,
        ),
    >(
        "SELECT v.id,
                v.voucher_number,
                v.posting_date,
                v.period_code,
                v.description,
                l.account_code,
                COALESCE(c.name_vi, l.account_code) AS account_name,
                l.debit,
                l.credit,
                v.status
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         LEFT JOIN chart_of_accounts c
           ON c.company_id = l.company_id AND c.account_code = l.account_code
         WHERE l.company_id = $1
           AND v.status IN ('POSTED', 'REVERSED')
           AND v.posting_date BETWEEN $2 AND $3
           AND ($4::text IS NULL OR l.account_code = $4)
         ORDER BY v.posting_date ASC, v.id ASC, l.line_no ASC
         LIMIT 500",
    )
    .bind(&client.company_id)
    .bind(from_date)
    .bind(to_date)
    .bind(acc_filter)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (period_debit, period_credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(l.debit), 0), COALESCE(SUM(l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1
           AND v.status IN ('POSTED', 'REVERSED')
           AND v.posting_date BETWEEN $2 AND $3
           AND ($4::text IS NULL OR l.account_code = $4)",
    )
    .bind(&client.company_id)
    .bind(from_date)
    .bind(to_date)
    .bind(acc_filter)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let entries: Vec<GeneralLedgerEntryDto> = rows
        .into_iter()
        .map(
            |(
                voucher_id,
                voucher_number,
                posting_date,
                period_code,
                description,
                account_code,
                account_name,
                debit,
                credit,
                status,
            )| GeneralLedgerEntryDto {
                voucher_id,
                voucher_number,
                posting_date,
                period_code,
                description,
                account_code,
                account_name,
                debit,
                credit,
                status,
            },
        )
        .collect();

    let (closing_debit, closing_credit) =
        split_debit_credit_net((opening_debit - opening_credit) + (period_debit - period_credit));

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "from_date": from_date,
        "to_date": to_date,
        "account_code": acc_filter,
        "opening_debit": opening_debit,
        "opening_credit": opening_credit,
        "period_debit": period_debit,
        "period_credit": period_credit,
        "closing_debit": closing_debit,
        "closing_credit": closing_credit,
        "entries": entries
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_opening_rows_enforces_equilibrium() {
        let ok = validate_opening_rows(&[
            OpeningBalanceRow {
                code: "1111".into(),
                debit: Decimal::new(500_000, 0),
                credit: Decimal::ZERO,
            },
            OpeningBalanceRow {
                code: "4111".into(),
                debit: Decimal::ZERO,
                credit: Decimal::new(500_000, 0),
            },
        ]);
        assert!(ok.is_ok());

        let bad = validate_opening_rows(&[
            OpeningBalanceRow {
                code: "1111".into(),
                debit: Decimal::new(500_000, 0),
                credit: Decimal::ZERO,
            },
            OpeningBalanceRow {
                code: "4111".into(),
                debit: Decimal::ZERO,
                credit: Decimal::new(400_000, 0),
            },
        ]);
        assert!(bad.is_err());
    }

    #[test]
    fn split_debit_credit_net_handles_positive_and_negative() {
        assert_eq!(
            split_debit_credit_net(Decimal::new(100, 0)),
            (Decimal::new(100, 0), Decimal::ZERO)
        );
        assert_eq!(
            split_debit_credit_net(Decimal::new(-75, 0)),
            (Decimal::ZERO, Decimal::new(75, 0))
        );
    }
}
