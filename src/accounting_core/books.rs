//! Statutory Accounting Books: Opening Balances & General Ledger / General Journal (Luật 88/2015 Đ.24–26).

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, web};
use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

pub use crate::accounting_core::opening_subledger::handlers::{
    OpeningBalanceRow, OpeningBalancesRequest, get_opening_balances, post_opening_balances,
    split_debit_credit_net, validate_opening_rows,
};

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
