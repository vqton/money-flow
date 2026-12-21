//! Tax & Statutory Financial Statements (`B 01-DN`, `B 02-DN`, VAT summary).

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Query parameter for period-scoped reports.
#[derive(Debug, Deserialize)]
pub struct PeriodQuery {
    /// Accounting period code (e.g. `2026-01`).
    pub period_code: String,
}

/// Query parameter for point-in-time Balance Sheet (`B 01-DN`).
#[derive(Debug, Deserialize)]
pub struct AsOfQuery {
    /// Cut-off date (`YYYY-MM-DD`).
    pub as_of: NaiveDate,
}

/// VAT summary DTO.
#[derive(Debug, Serialize)]
pub struct VatSummaryDto {
    /// Period code.
    pub period_code: String,
    /// Output VAT (`3331*`, credit - debit).
    pub output_vat: Decimal,
    /// Deductible input VAT (`1331*`, debit - credit).
    pub input_vat: Decimal,
    /// Net VAT payable (`> 0`) or carried forward (`<= 0`).
    pub net_vat_payable: Decimal,
}

/// Computes net VAT payable (`output_vat - input_vat`).
pub fn compute_vat_net(output_vat: Decimal, input_vat: Decimal) -> Decimal {
    output_vat - input_vat
}

/// Income Statement (`B 02-DN`) DTO.
#[derive(Debug, Serialize)]
pub struct IncomeStatementDto {
    /// Period code.
    pub period_code: String,
    /// Net revenue (`511*`).
    pub revenue: Decimal,
    /// Cost of goods sold (`632*`).
    pub cogs: Decimal,
    /// Gross profit (`revenue - cogs`).
    pub gross_profit: Decimal,
    /// Operating expenses (`641*`, `642*`).
    pub operating_expenses: Decimal,
    /// Net operating profit (`gross_profit - operating_expenses`).
    pub net_profit: Decimal,
}

/// Computes `gross_profit` and `net_profit` from revenue, COGS, and operating expenses.
pub fn compute_income_statement(
    revenue: Decimal,
    cogs: Decimal,
    operating_expenses: Decimal,
) -> (Decimal, Decimal) {
    let gross_profit = revenue - cogs;
    let net_profit = gross_profit - operating_expenses;
    (gross_profit, net_profit)
}

/// Statement of Financial Position (`B 01-DN`) DTO.
#[derive(Debug, Serialize)]
pub struct BalanceSheetDto {
    /// Cut-off date.
    pub as_of: NaiveDate,
    /// Total Assets (`1*`, `2*`).
    pub total_assets: Decimal,
    /// Total Liabilities (`3*`).
    pub total_liabilities: Decimal,
    /// Total Equity (`4*`).
    pub total_equity: Decimal,
    /// Whether `total_assets == total_liabilities + total_equity`.
    pub is_balanced: bool,
}

/// Checks `total_assets == total_liabilities + total_equity`.
pub fn check_balance_sheet_equilibrium(
    total_assets: Decimal,
    total_liabilities: Decimal,
    total_equity: Decimal,
) -> bool {
    total_assets == total_liabilities + total_equity
}

/// Returns VAT summary (output `3331*` vs input `1331*`) for a period.
#[get("/api/v1/tax/vat-summary")]
pub async fn vat_summary(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<PeriodQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let output_vat = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.period_code = $2 AND l.account_code LIKE '3331%'",
    )
    .bind(&client.company_id)
    .bind(&query.period_code)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let input_vat = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.period_code = $2 AND l.account_code LIKE '1331%'",
    )
    .bind(&client.company_id)
    .bind(&query.period_code)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(VatSummaryDto {
        period_code: query.period_code.clone(),
        output_vat,
        input_vat,
        net_vat_payable: compute_vat_net(output_vat, input_vat),
    }))
}

/// Returns Income Statement (`B 02-DN`) for a period.
#[get("/api/v1/reports/income-statement")]
pub async fn income_statement(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<PeriodQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let revenue = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.period_code = $2 AND l.account_code LIKE '511%'",
    )
    .bind(&client.company_id)
    .bind(&query.period_code)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let cogs = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.period_code = $2 AND l.account_code LIKE '632%'",
    )
    .bind(&client.company_id)
    .bind(&query.period_code)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let operating_expenses = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.period_code = $2
           AND (l.account_code LIKE '641%' OR l.account_code LIKE '642%')",
    )
    .bind(&client.company_id)
    .bind(&query.period_code)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (gross_profit, net_profit) = compute_income_statement(revenue, cogs, operating_expenses);

    Ok(HttpResponse::Ok().json(IncomeStatementDto {
        period_code: query.period_code.clone(),
        revenue,
        cogs,
        gross_profit,
        operating_expenses,
        net_profit,
    }))
}

/// Returns Statement of Financial Position (`B 01-DN`) as of a cut-off date.
#[get("/api/v1/reports/balance-sheet")]
pub async fn balance_sheet(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<AsOfQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let total_assets = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.posting_date <= $2
           AND (l.account_code LIKE '1%' OR l.account_code LIKE '2%')",
    )
    .bind(&client.company_id)
    .bind(query.as_of)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let total_liabilities = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.posting_date <= $2
           AND l.account_code LIKE '3%'",
    )
    .bind(&client.company_id)
    .bind(query.as_of)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let total_equity = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.posting_date <= $2
           AND l.account_code LIKE '4%'",
    )
    .bind(&client.company_id)
    .bind(query.as_of)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let is_balanced =
        check_balance_sheet_equilibrium(total_assets, total_liabilities, total_equity);

    Ok(HttpResponse::Ok().json(BalanceSheetDto {
        as_of: query.as_of,
        total_assets,
        total_liabilities,
        total_equity,
        is_balanced,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vat_net_calculation() {
        assert_eq!(
            compute_vat_net(Decimal::new(10_000_000, 0), Decimal::new(4_000_000, 0)),
            Decimal::new(6_000_000, 0)
        );
    }

    #[test]
    fn income_statement_calculation() {
        let (gross, net) = compute_income_statement(
            Decimal::new(50_000_000, 0),
            Decimal::new(30_000_000, 0),
            Decimal::new(5_000_000, 0),
        );
        assert_eq!(gross, Decimal::new(20_000_000, 0));
        assert_eq!(net, Decimal::new(15_000_000, 0));
    }

    #[test]
    fn balance_sheet_equilibrium_check() {
        assert!(check_balance_sheet_equilibrium(
            Decimal::new(100, 0),
            Decimal::new(40, 0),
            Decimal::new(60, 0),
        ));
        assert!(!check_balance_sheet_equilibrium(
            Decimal::new(100, 0),
            Decimal::new(40, 0),
            Decimal::new(59, 0),
        ));
    }
}
