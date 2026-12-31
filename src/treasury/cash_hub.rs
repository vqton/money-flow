//! Cash & Bank hub: internal transfers (`111`/`112`), overview KPIs, and statutory cash/bank book (S07-DN / S08-DN).

use crate::{
    accounting_core::{
        VoucherLineInput,
        context::ActiveClient,
        vouchers::{VoucherDto, post_voucher_in_tx},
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

const TRANSFER_ACTION: &str = "CASH_TRANSFER";

/// Request payload for an internal cash/bank transfer.
#[derive(Debug, Deserialize)]
pub struct TransferRequest {
    /// Source account (`111*` / `112*`), credited.
    pub from_account: String,
    /// Destination account (`111*` / `112*`), debited.
    pub to_account: String,
    /// Transfer amount (`> 0`).
    pub amount: Decimal,
    /// Posting date.
    pub posting_date: NaiveDate,
    /// Free-text description.
    pub description: String,
    /// Client idempotency key.
    pub idempotency_key: String,
}

/// Response for an internal transfer.
#[derive(Debug, Serialize)]
pub struct TransferResponse {
    /// Posted voucher.
    pub voucher: VoucherDto,
    /// `true` when this call replayed an earlier request.
    pub replayed: bool,
}

/// Returns `true` for cash (`111*`) or bank (`112*`) account codes.
pub fn is_cash_or_bank(code: &str) -> bool {
    code.starts_with("111") || code.starts_with("112")
}

/// Builds balanced transfer lines (`Dr to / Cr from`) after validation.
pub fn build_transfer_lines(
    from: &str,
    to: &str,
    amount: Decimal,
) -> Result<Vec<VoucherLineInput>, ApiError> {
    let (from, to) = (from.trim(), to.trim());
    if !is_cash_or_bank(from) || !is_cash_or_bank(to) {
        return Err(ApiError::UnprocessableEntity(
            "both accounts must be 111* cash or 112* bank accounts".to_string(),
        ));
    }
    if from == to {
        return Err(ApiError::UnprocessableEntity(
            "from_account and to_account must differ".to_string(),
        ));
    }
    if amount <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "amount must be > 0".to_string(),
        ));
    }
    Ok(vec![
        VoucherLineInput {
            account_code: to.to_string(),
            debit: amount,
            credit: Decimal::ZERO,
        },
        VoucherLineInput {
            account_code: from.to_string(),
            debit: Decimal::ZERO,
            credit: amount,
        },
    ])
}

/// Posts an internal transfer between cash/bank accounts (idempotent, period-locked, audited).
#[post("/api/v1/treasury/cash/transfers")]
pub async fn post_cash_transfer(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<TransferRequest>,
) -> Result<HttpResponse, ApiError> {
    let lines = build_transfer_lines(&body.from_account, &body.to_account, body.amount)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        body.description.trim(),
        body.idempotency_key.trim(),
        &lines,
    )
    .await?;

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(TransferResponse {
            voucher,
            replayed: true,
        }));
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, $3, 'voucher', $4, $5::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(TRANSFER_ACTION)
    .bind(voucher.id.to_string())
    .bind(
        serde_json::json!({
            "from": body.from_account.trim(),
            "to": body.to_account.trim(),
            "amount": body.amount.to_string(),
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(HttpResponse::Created().json(TransferResponse {
        voucher,
        replayed: false,
    }))
}

/// Query for `GET /api/v1/treasury/cash/overview`.
#[derive(Debug, Deserialize)]
pub struct OverviewQuery {
    /// Range start (inclusive) for receipts/payments and rows.
    pub from: Option<NaiveDate>,
    /// Range end (inclusive); balances are computed up to this date.
    pub to: Option<NaiveDate>,
    /// `CASH` (`111*`), `BANK` (`112*`) or omitted for both.
    pub account_type: Option<String>,
}

/// One voucher row touching cash/bank accounts.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct CashOverviewRowDto {
    /// Voucher ID.
    pub voucher_id: i64,
    /// Voucher number.
    pub voucher_number: String,
    /// Posting date.
    pub posting_date: NaiveDate,
    /// Description.
    pub description: String,
    /// Voucher status.
    pub status: String,
    /// Cash/bank debit total (receipt).
    pub receipt: Decimal,
    /// Cash/bank credit total (payment).
    pub payment: Decimal,
    /// `true` for internal transfers (excluded from KPIs).
    pub is_transfer: bool,
}

/// Overview KPIs and rows.
#[derive(Debug, Serialize)]
pub struct CashOverviewDto {
    /// Cash (`111*`) balance up to `to`.
    pub cash_balance: Decimal,
    /// Bank (`112*`) balance up to `to`.
    pub bank_balance: Decimal,
    /// Receipts in range, excluding internal transfers.
    pub total_receipts: Decimal,
    /// Payments in range, excluding internal transfers.
    pub total_payments: Decimal,
    /// Voucher rows in range (newest first, max 200).
    pub rows: Vec<CashOverviewRowDto>,
}

fn normalize_account_type(kind: Option<&str>) -> Result<&'static str, ApiError> {
    match kind.map(str::trim).filter(|s| !s.is_empty()) {
        None | Some("ALL") => Ok("ALL"),
        Some("CASH") => Ok("CASH"),
        Some("BANK") => Ok("BANK"),
        Some(_) => Err(ApiError::UnprocessableEntity(
            "account_type must be CASH, BANK, or ALL".to_string(),
        )),
    }
}

/// Returns cash/bank KPIs and voucher rows for a date range.
#[get("/api/v1/treasury/cash/overview")]
pub async fn cash_overview(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<OverviewQuery>,
) -> Result<HttpResponse, ApiError> {
    let acct_kind = normalize_account_type(query.account_type.as_deref())?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let from = query
        .from
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(1900, 1, 1).unwrap_or_default());
    let to = query
        .to
        .unwrap_or_else(|| NaiveDate::from_ymd_opt(2999, 12, 31).unwrap_or_default());

    let (cash_balance, bank_balance): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(CASE WHEN l.account_code LIKE '111%' THEN l.debit - l.credit END), 0),
                COALESCE(SUM(CASE WHEN l.account_code LIKE '112%' THEN l.debit - l.credit END), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.posting_date <= $2",
    )
    .bind(&client.company_id)
    .bind(to)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (total_receipts, total_payments): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(l.debit), 0), COALESCE(SUM(l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1
           AND v.status = 'POSTED'
           AND COALESCE(v.correction_type, '') <> 'FULL_REVERSAL'
           AND v.posting_date >= $2 AND v.posting_date <= $3
           AND (($5 = 'ALL' AND (l.account_code LIKE '111%' OR l.account_code LIKE '112%'))
             OR ($5 = 'CASH' AND l.account_code LIKE '111%')
             OR ($5 = 'BANK' AND l.account_code LIKE '112%'))
           AND NOT EXISTS (
               SELECT 1 FROM audit_logs a
               WHERE a.company_id = v.company_id
                 AND a.entity_type = 'voucher'
                 AND a.action = $4
                 AND (a.entity_id = v.id::text OR a.entity_id = COALESCE(v.reversal_of_voucher_id, 0)::text)
           )",
    )
    .bind(&client.company_id)
    .bind(from)
    .bind(to)
    .bind(TRANSFER_ACTION)
    .bind(acct_kind)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let rows = sqlx::query_as::<_, CashOverviewRowDto>(
        "SELECT v.id AS voucher_id, v.voucher_number, v.posting_date, v.description, v.status,
                COALESCE(SUM(l.debit), 0) AS receipt, COALESCE(SUM(l.credit), 0) AS payment,
                EXISTS (
                    SELECT 1 FROM audit_logs a
                    WHERE a.company_id = v.company_id
                      AND a.entity_type = 'voucher'
                      AND a.action = $4
                      AND (a.entity_id = v.id::text OR a.entity_id = COALESCE(v.reversal_of_voucher_id, 0)::text)
                ) AS is_transfer
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED')
           AND v.posting_date >= $2 AND v.posting_date <= $3
           AND (($5 = 'ALL' AND (l.account_code LIKE '111%' OR l.account_code LIKE '112%'))
             OR ($5 = 'CASH' AND l.account_code LIKE '111%')
             OR ($5 = 'BANK' AND l.account_code LIKE '112%'))
         GROUP BY v.id, v.voucher_number, v.posting_date, v.description, v.status, v.company_id, v.reversal_of_voucher_id
         ORDER BY v.posting_date DESC, v.id DESC
         LIMIT 200",
    )
    .bind(&client.company_id)
    .bind(from)
    .bind(to)
    .bind(TRANSFER_ACTION)
    .bind(acct_kind)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(CashOverviewDto {
        cash_balance,
        bank_balance,
        total_receipts,
        total_payments,
        rows,
    }))
}

/// Sums receipts and payments of non-transfer rows.
pub fn sum_kpis(rows: &[CashOverviewRowDto]) -> (Decimal, Decimal) {
    rows.iter()
        .filter(|r| !r.is_transfer)
        .fold((Decimal::ZERO, Decimal::ZERO), |(rec, pay), r| {
            (rec + r.receipt, pay + r.payment)
        })
}

/// Query for `GET /api/v1/treasury/cash/book`.
#[derive(Debug, Deserialize)]
pub struct BookQuery {
    /// Exact account code (`1111`, `1121`, ...).
    pub account: String,
    /// Period (`YYYY-MM`).
    pub period_code: String,
}

/// One cash/bank book row.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct CashBookRowDto {
    /// Voucher ID.
    pub voucher_id: i64,
    /// Voucher number.
    pub voucher_number: String,
    /// Posting date.
    pub posting_date: NaiveDate,
    /// Description.
    pub description: String,
    /// Receipt (debit).
    pub receipt: Decimal,
    /// Payment (credit).
    pub payment: Decimal,
    /// Running balance after this row.
    pub balance: Decimal,
}

/// Cash/bank book for an account and period.
#[derive(Debug, Serialize)]
pub struct CashBookDto {
    /// Account code.
    pub account: String,
    /// Period code.
    pub period_code: String,
    /// Opening balance.
    pub opening: Decimal,
    /// Rows with running balance.
    pub rows: Vec<CashBookRowDto>,
    /// Closing balance.
    pub closing: Decimal,
}

/// Raw book entry before running balance.
pub type BookEntry = (i64, String, NaiveDate, String, Decimal, Decimal);

/// Computes running balances from `opening` over ordered entries; returns rows and closing balance.
pub fn compute_running_balance(
    opening: Decimal,
    entries: Vec<BookEntry>,
) -> (Vec<CashBookRowDto>, Decimal) {
    let mut balance = opening;
    let rows = entries
        .into_iter()
        .map(
            |(voucher_id, voucher_number, posting_date, description, receipt, payment)| {
                balance += receipt - payment;
                CashBookRowDto {
                    voucher_id,
                    voucher_number,
                    posting_date,
                    description,
                    receipt,
                    payment,
                    balance,
                }
            },
        )
        .collect();
    (rows, balance)
}

/// Returns the statutory cash/bank book (S07-DN / S08-DN) for an account and period.
#[get("/api/v1/treasury/cash/book")]
pub async fn cash_book(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<BookQuery>,
) -> Result<HttpResponse, ApiError> {
    let account = query.account.trim().to_string();
    if !is_cash_or_bank(&account) {
        return Err(ApiError::UnprocessableEntity(
            "account must be a 111* cash or 112* bank account".to_string(),
        ));
    }
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let (start, end): (NaiveDate, NaiveDate) = sqlx::query_as(
        "SELECT start_date, end_date FROM accounting_periods WHERE company_id = $1 AND period_code = $2",
    )
    .bind(&client.company_id)
    .bind(query.period_code.trim())
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("period {} not found", query.period_code)))?;

    let opening: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND l.account_code = $2
           AND v.status IN ('POSTED', 'REVERSED') AND v.posting_date < $3",
    )
    .bind(&client.company_id)
    .bind(&account)
    .bind(start)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let entries = sqlx::query_as::<_, BookEntry>(
        "SELECT v.id, v.voucher_number, v.posting_date, v.description,
                SUM(l.debit), SUM(l.credit)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND l.account_code = $2
           AND v.status IN ('POSTED', 'REVERSED')
           AND v.posting_date >= $3 AND v.posting_date <= $4
         GROUP BY v.id, v.voucher_number, v.posting_date, v.description
         ORDER BY v.posting_date ASC, v.id ASC",
    )
    .bind(&client.company_id)
    .bind(&account)
    .bind(start)
    .bind(end)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (rows, closing) = compute_running_balance(opening, entries);
    Ok(HttpResponse::Ok().json(CashBookDto {
        account,
        period_code: query.period_code.trim().to_string(),
        opening,
        rows,
        closing,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_lines_balance_and_validate() {
        let lines = build_transfer_lines("1111", "1121", Decimal::new(100, 0)).unwrap();
        assert_eq!(lines[0].account_code, "1121");
        assert_eq!(lines[0].debit, Decimal::new(100, 0));
        assert_eq!(lines[1].account_code, "1111");
        assert_eq!(lines[1].credit, Decimal::new(100, 0));
        for bad in [
            build_transfer_lines("1111", "1111", Decimal::ONE),
            build_transfer_lines("1111", "1121", Decimal::ZERO),
            build_transfer_lines("1111", "642", Decimal::ONE),
        ] {
            assert!(matches!(bad, Err(ApiError::UnprocessableEntity(_))));
        }
    }

    #[test]
    fn running_balance_reconciles_opening_receipts_payments_closing() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let entries = vec![
            (
                1,
                "PT1".to_string(),
                d,
                "a".to_string(),
                Decimal::new(500, 0),
                Decimal::ZERO,
            ),
            (
                2,
                "PC1".to_string(),
                d,
                "b".to_string(),
                Decimal::ZERO,
                Decimal::new(200, 0),
            ),
        ];
        let (rows, closing) = compute_running_balance(Decimal::new(100, 0), entries);
        assert_eq!(rows[0].balance, Decimal::new(600, 0));
        assert_eq!(rows[1].balance, Decimal::new(400, 0));
        assert_eq!(closing, Decimal::new(400, 0));
    }

    #[test]
    fn account_filter_rejects_unknown_type() {
        assert!(normalize_account_type(Some("X")).is_err());
        assert_eq!(normalize_account_type(Some("CASH")).unwrap(), "CASH");
        assert_eq!(normalize_account_type(None).unwrap(), "ALL");
    }

    #[actix_web::test]
    async fn endpoints_require_authentication() {
        let lazy = sqlx::postgres::PgPoolOptions::new()
            .connect_lazy("postgres://dev:123456@127.0.0.1:5432/accounting_control")
            .expect("lazy pool url");
        let app = actix_web::test::init_service(
            actix_web::App::new()
                .app_data(web::Data::new(lazy))
                .app_data(web::Data::new(AppConfig::from_env()))
                .service(cash_overview)
                .service(cash_book)
                .service(post_cash_transfer),
        )
        .await;
        for uri in [
            "/api/v1/treasury/cash/overview",
            "/api/v1/treasury/cash/book?account=1111&period_code=2026-12",
        ] {
            let resp = actix_web::test::call_service(
                &app,
                actix_web::test::TestRequest::get().uri(uri).to_request(),
            )
            .await;
            assert_eq!(resp.status(), actix_web::http::StatusCode::UNAUTHORIZED);
        }
    }
}
