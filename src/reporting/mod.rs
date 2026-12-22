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

/// Income Statement (`B 02-DN`) DTO per Circular 99/2025/TT-BTC (D-02).
#[derive(Debug, Serialize)]
pub struct IncomeStatementDto {
    /// Period code.
    pub period_code: String,
    /// Gross revenue (`511*`, Line 01).
    pub gross_revenue: Decimal,
    /// Revenue deductions (`521*`, Line 02).
    pub revenue_deductions: Decimal,
    /// Net revenue (`511* - 521*`, Line 10).
    pub revenue: Decimal,
    /// Cost of goods sold (`632*`, Line 11).
    pub cogs: Decimal,
    /// Gross profit (`revenue - cogs`, Line 20).
    pub gross_profit: Decimal,
    /// Financial income (`515*`, Line 22).
    pub financial_income: Decimal,
    /// Financial expenses (`635*`, Line 23).
    pub financial_expenses: Decimal,
    /// Selling expenses (`641*`, Line 25).
    pub selling_expenses: Decimal,
    /// General & administrative expenses (`642*`, Line 26).
    pub admin_expenses: Decimal,
    /// Total operating expenses (`641* + 642*`).
    pub operating_expenses: Decimal,
    /// Net operating profit (Line 30 = `20 + 22 - (23 + 25 + 26)`).
    pub operating_profit: Decimal,
    /// Other income (`711*`, Line 31).
    pub other_income: Decimal,
    /// Other expenses (`811*`, Line 32).
    pub other_expenses: Decimal,
    /// Corporate income tax expense (`821*`, Lines 51/52).
    pub cit_expense: Decimal,
    /// Net profit after tax (`operating_profit + other_income - other_expenses - cit_expense`, Line 60).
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

/// Returns Income Statement (`B 02-DN`) for a period using approved Circular 99/2025/TT-BTC (D-02) mapping.
#[get("/api/v1/reports/income-statement")]
pub async fn income_statement(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<PeriodQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let sum_prefix = |prefix: &'static str, credit_normal: bool| {
        let pool = client.pool.clone();
        let company_id = client.company_id.clone();
        let period_code = query.period_code.clone();
        async move {
            let sql = if credit_normal {
                "SELECT COALESCE(SUM(l.credit - l.debit), 0)
                 FROM voucher_lines l
                 JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
                 WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.period_code = $2 AND l.account_code LIKE $3
                   AND NOT EXISTS (
                       SELECT 1 FROM voucher_lines c
                       WHERE c.voucher_id = v.id AND c.company_id = v.company_id AND c.account_code = '911'
                   )"
            } else {
                "SELECT COALESCE(SUM(l.debit - l.credit), 0)
                 FROM voucher_lines l
                 JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
                 WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.period_code = $2 AND l.account_code LIKE $3
                   AND NOT EXISTS (
                       SELECT 1 FROM voucher_lines c
                       WHERE c.voucher_id = v.id AND c.company_id = v.company_id AND c.account_code = '911'
                   )"
            };
            sqlx::query_scalar::<_, Decimal>(sql)
                .bind(&company_id)
                .bind(&period_code)
                .bind(format!("{prefix}%"))
                .fetch_one(&pool)
                .await
                .map_err(|e| ApiError::Internal(e.to_string()))
        }
    };

    let (
        gross_revenue,
        revenue_deductions,
        cogs,
        financial_income,
        financial_expenses,
        selling_expenses,
        admin_expenses,
        other_income,
        other_expenses,
        cit_expense,
    ) = tokio::try_join!(
        sum_prefix("511", true),
        sum_prefix("521", false),
        sum_prefix("632", false),
        sum_prefix("515", true),
        sum_prefix("635", false),
        sum_prefix("641", false),
        sum_prefix("642", false),
        sum_prefix("711", true),
        sum_prefix("811", false),
        sum_prefix("821", false),
    )?;

    let revenue = gross_revenue - revenue_deductions;
    let gross_profit = revenue - cogs;
    let operating_expenses = selling_expenses + admin_expenses;
    let operating_profit =
        gross_profit + financial_income - (financial_expenses + selling_expenses + admin_expenses);
    let net_profit = operating_profit + other_income - other_expenses - cit_expense;

    Ok(HttpResponse::Ok().json(IncomeStatementDto {
        period_code: query.period_code.clone(),
        gross_revenue,
        revenue_deductions,
        revenue,
        cogs,
        gross_profit,
        financial_income,
        financial_expenses,
        selling_expenses,
        admin_expenses,
        operating_expenses,
        operating_profit,
        other_income,
        other_expenses,
        cit_expense,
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
           AND (l.account_code LIKE '4%' OR l.account_code ~ '^[56789]')",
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

/// Live client dashboard KPIs (`111/112`, `131`, `331`, `156`).
#[derive(Debug, Serialize)]
pub struct DashboardKpisDto {
    /// Cut-off date (`YYYY-MM-DD`).
    pub as_of: NaiveDate,
    /// Cash & bank balance (`111*` + `112*`).
    pub cash_and_bank: Decimal,
    /// Accounts receivable (`131*`).
    pub ar_total: Decimal,
    /// Accounts payable (`331*`).
    pub ap_total: Decimal,
    /// Inventory control balance (`156*`).
    pub inventory_total: Decimal,
}

/// Returns live GL control balances for the client workspace dashboard (`UC-13`).
#[get("/api/v1/reports/dashboard-kpis")]
pub async fn dashboard_kpis(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<AsOfQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let (cash_and_bank, ar_total, ap_total, inventory_total): (Decimal, Decimal, Decimal, Decimal) =
        sqlx::query_as(
            "SELECT
                COALESCE(SUM(CASE WHEN l.account_code LIKE '111%' OR l.account_code LIKE '112%' THEN l.debit - l.credit ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN l.account_code LIKE '131%' THEN l.debit - l.credit ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN l.account_code LIKE '331%' THEN l.credit - l.debit ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN l.account_code LIKE '156%' THEN l.debit - l.credit ELSE 0 END), 0)
             FROM voucher_lines l
             JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
             WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.posting_date <= $2",
        )
        .bind(&client.company_id)
        .bind(query.as_of)
        .fetch_one(&client.pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(DashboardKpisDto {
        as_of: query.as_of,
        cash_and_bank,
        ar_total,
        ap_total,
        inventory_total,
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
