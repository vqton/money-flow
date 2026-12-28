//! Statutory VAT Invoice Ledger (`Bảng kê 01/GTGT`) & CIT Provision (`8211`/`3334`).

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
    reporting::compute_income_statement_for_period,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Query parameter for statutory VAT invoice ledger (`Bảng kê 01/GTGT`).
#[derive(Debug, Deserialize)]
pub struct VatLedgerQuery {
    /// Period code (e.g. `2026-01`).
    pub period_code: String,
    /// Optional direction filter: `INPUT` (`133*`) or `OUTPUT` (`3331*`).
    #[serde(default)]
    pub direction: Option<String>,
}

/// One row of `Bảng kê 01/GTGT` (VAT invoice register).
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct VatLedgerRowDto {
    /// Voucher ID.
    pub voucher_id: i64,
    /// Gapless voucher number.
    pub voucher_number: String,
    /// Posting date.
    pub posting_date: NaiveDate,
    /// `INPUT` or `OUTPUT`.
    pub direction: String,
    /// E-invoice serial.
    pub invoice_serial: Option<String>,
    /// E-invoice number.
    pub invoice_no: Option<String>,
    /// E-invoice issue date.
    pub invoice_date: Option<NaiveDate>,
    /// Counterparty tax code (MST).
    pub partner_tax_code: Option<String>,
    /// Description.
    pub description: String,
    /// Net VAT amount (`> 0`).
    pub vat_amount: Decimal,
}

/// Returns itemized VAT invoice ledger (`Bảng kê 01/GTGT`) for a period.
#[get("/api/v1/tax/vat-ledger")]
pub async fn vat_ledger(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<VatLedgerQuery>,
) -> Result<HttpResponse, ApiError> {
    let dir_filter = query
        .direction
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_uppercase);
    if let Some(ref d) = dir_filter
        && d != "INPUT"
        && d != "OUTPUT"
    {
        return Err(ApiError::UnprocessableEntity(
            "direction must be INPUT or OUTPUT".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, VatLedgerRowDto>(
        "SELECT v.id AS voucher_id,
                v.voucher_number,
                v.posting_date,
                CASE WHEN l.account_code LIKE '3331%' THEN 'OUTPUT' ELSE 'INPUT' END AS direction,
                v.invoice_serial,
                v.invoice_no,
                v.invoice_date,
                v.partner_tax_code,
                v.description,
                SUM(CASE WHEN l.account_code LIKE '3331%' THEN l.credit - l.debit ELSE l.debit - l.credit END) AS vat_amount
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1
           AND v.period_code = $2
           AND v.status IN ('POSTED', 'REVERSED')
           AND (l.account_code LIKE '133%' OR l.account_code LIKE '3331%')
           AND ($3::TEXT IS NULL
                OR ($3 = 'OUTPUT' AND l.account_code LIKE '3331%')
                OR ($3 = 'INPUT' AND l.account_code LIKE '133%'))
         GROUP BY v.id, v.voucher_number, v.posting_date, direction,
                  v.invoice_serial, v.invoice_no, v.invoice_date, v.partner_tax_code, v.description
         HAVING SUM(CASE WHEN l.account_code LIKE '3331%' THEN l.credit - l.debit ELSE l.debit - l.credit END) <> 0
         ORDER BY COALESCE(v.invoice_date, v.posting_date) ASC, v.id ASC",
    )
    .bind(&client.company_id)
    .bind(&query.period_code)
    .bind(dir_filter.as_deref())
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Request payload to calculate and post quarterly/annual Corporate Income Tax (CIT) provision (`8211`/`3334`).
#[derive(Debug, Deserialize)]
pub struct CitProvisionRequest {
    /// Accounting period code (e.g. `2026-03` or `2026-12`).
    pub period_code: String,
    /// Non-deductible expenses per CIT Law (`>= 0`).
    #[serde(default)]
    pub non_deductible_expenses: Decimal,
    /// Eligible tax loss carryforward (`>= 0`).
    #[serde(default)]
    pub loss_carryforward: Decimal,
    /// Statutory CIT rate (defaults to `0.20` = 20%).
    #[serde(default)]
    pub tax_rate: Option<Decimal>,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
}

/// Response DTO for CIT provision run.
#[derive(Debug, Serialize)]
pub struct CitProvisionDto {
    /// Period code.
    pub period_code: String,
    /// Accounting profit before CIT.
    pub accounting_profit: Decimal,
    /// Non-deductible expenses added back.
    pub non_deductible_expenses: Decimal,
    /// Loss carryforward deducted.
    pub loss_carryforward: Decimal,
    /// Applied CIT rate.
    pub tax_rate: Decimal,
    /// Computed CIT amount (`>= 0`, rounded to integer VND).
    pub cit_amount: Decimal,
    /// Posted voucher ID (`None` when `cit_amount == 0`).
    pub voucher_id: Option<i64>,
    /// Whether this was an idempotent replay.
    pub replayed: bool,
}

/// Pure CIT calculation: `max(0, (accounting_profit + non_deductible - loss_carryforward) * tax_rate)`.
pub fn compute_cit_amount(
    accounting_profit: Decimal,
    non_deductible_expenses: Decimal,
    loss_carryforward: Decimal,
    tax_rate: Decimal,
) -> Decimal {
    let taxable = accounting_profit + non_deductible_expenses - loss_carryforward;
    if taxable <= Decimal::ZERO || tax_rate <= Decimal::ZERO {
        Decimal::ZERO
    } else {
        (taxable * tax_rate).round_dp(0)
    }
}

/// Calculates and posts Corporate Income Tax provision (`Dr 8211 / Cr 3334`) idempotently per period.
#[post("/api/v1/tax/cit-provision")]
pub async fn post_cit_provision(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CitProvisionRequest>,
) -> Result<HttpResponse, ApiError> {
    let period_code = body.period_code.trim();
    let key = body.idempotency_key.trim();
    if period_code.is_empty() || key.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "period_code and idempotency_key must not be empty".to_string(),
        ));
    }
    let explicit_rate = body.tax_rate;
    if body.non_deductible_expenses < Decimal::ZERO
        || body.loss_carryforward < Decimal::ZERO
        || explicit_rate.is_some_and(|r| r < Decimal::ZERO)
    {
        return Err(ApiError::UnprocessableEntity(
            "CIT parameters must be non-negative".to_string(),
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

    let tax_rate = match explicit_rate {
        Some(r) => r,
        None => {
            crate::firm::policy_params::resolve_policy_value(
                control_pool.get_ref(),
                "CIT_STANDARD_RATE",
                period_end,
            )
            .await?
        }
    };

    if let Some((voucher_id, accounting_profit, non_ded, loss_cf, rate, cit_amount, existing_key)) =
        sqlx::query_as::<_, (Option<i64>, Decimal, Decimal, Decimal, Decimal, Decimal, String)>(
            "SELECT voucher_id, accounting_profit, non_deductible_expenses, loss_carryforward, tax_rate, cit_amount, idempotency_key
             FROM cit_provision_runs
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
                "CIT provision for period {period_code} already ran with a different idempotency_key"
            )));
        }
        return Ok(HttpResponse::Ok().json(CitProvisionDto {
            period_code: period_code.to_string(),
            accounting_profit,
            non_deductible_expenses: non_ded,
            loss_carryforward: loss_cf,
            tax_rate: rate,
            cit_amount,
            voucher_id,
            replayed: true,
        }));
    }

    ensure_open_period(&mut tx, &client.company_id, period_end).await?;

    let income =
        compute_income_statement_for_period(&client.pool, &client.company_id, period_code).await?;
    let accounting_profit = income.net_profit + income.cit_expense;
    let cit_amount = compute_cit_amount(
        accounting_profit,
        body.non_deductible_expenses,
        body.loss_carryforward,
        tax_rate,
    );

    let voucher_id = if cit_amount > Decimal::ZERO {
        let lines = vec![
            VoucherLineInput {
                account_code: "8211".to_string(),
                debit: cit_amount,
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "3334".to_string(),
                debit: Decimal::ZERO,
                credit: cit_amount,
            },
        ];
        let (voucher, _) = post_voucher_in_tx(
            &client.pool,
            &mut tx,
            &client.company_id,
            user.user_id,
            period_end,
            &format!("Trích lập chi phí thuế TNDN kỳ {period_code}"),
            &body.idempotency_key,
            &lines,
        )
        .await?;
        Some(voucher.id)
    } else {
        None
    };

    sqlx::query(
        "INSERT INTO cit_provision_runs (company_id, period_code, voucher_id, idempotency_key, accounting_profit, non_deductible_expenses, loss_carryforward, tax_rate, cit_amount)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    )
    .bind(&client.company_id)
    .bind(period_code)
    .bind(voucher_id)
    .bind(key)
    .bind(accounting_profit)
    .bind(body.non_deductible_expenses)
    .bind(body.loss_carryforward)
    .bind(tax_rate)
    .bind(cit_amount)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(CitProvisionDto {
        period_code: period_code.to_string(),
        accounting_profit,
        non_deductible_expenses: body.non_deductible_expenses,
        loss_carryforward: body.loss_carryforward,
        tax_rate,
        cit_amount,
        voucher_id,
        replayed: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cit_calculation_handles_profit_and_loss() {
        assert_eq!(
            compute_cit_amount(
                Decimal::new(100_000_000, 0),
                Decimal::new(10_000_000, 0),
                Decimal::new(30_000_000, 0),
                Decimal::new(20, 2),
            ),
            Decimal::new(16_000_000, 0)
        );
        assert_eq!(
            compute_cit_amount(
                Decimal::new(-50_000_000, 0),
                Decimal::new(10_000_000, 0),
                Decimal::ZERO,
                Decimal::new(20, 2),
            ),
            Decimal::ZERO
        );
    }
}
