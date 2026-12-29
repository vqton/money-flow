//! Non-destructive payroll adjustment runs preserving immutable `payroll_runs`.

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        validate_voucher_lines, vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Request payload to post an idempotent non-destructive payroll adjustment run.
#[derive(Debug, Deserialize)]
pub struct CreatePayrollAdjustmentRequest {
    /// Target open accounting period (`YYYY-MM`).
    pub period_code: String,
    /// Earlier period whose immutable `payroll_runs` is being adjusted.
    pub reference_period_code: String,
    /// Gross salary delta.
    pub delta_gross: Decimal,
    /// Employer insurance delta.
    pub delta_employer_ins: Decimal,
    /// Employee insurance delta.
    pub delta_employee_ins: Decimal,
    /// PIT (`3335`) delta.
    pub delta_pit: Decimal,
    /// Net payable (`334`) delta.
    pub delta_net: Decimal,
    /// Expense account code (defaults to `642`).
    #[serde(default = "default_expense_account")]
    pub expense_account_code: String,
    /// Insurance payable account (`3383`, `3384`, or `3386`; defaults to `3383`).
    #[serde(default = "default_insurance_account")]
    pub insurance_account_code: String,
    /// Audit reason for the adjustment.
    pub reason: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
}

fn default_expense_account() -> String {
    "642".to_string()
}

fn default_insurance_account() -> String {
    "3383".to_string()
}

/// Payroll adjustment summary DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PayrollAdjustmentDto {
    /// Adjustment ID.
    pub id: i64,
    /// Target period code.
    pub period_code: String,
    /// Reference period code.
    pub reference_period_code: String,
    /// Linked GL voucher ID.
    pub voucher_id: i64,
    /// Gross salary delta.
    pub delta_gross: Decimal,
    /// Employer insurance delta.
    pub delta_employer_ins: Decimal,
    /// Employee insurance delta.
    pub delta_employee_ins: Decimal,
    /// PIT delta.
    pub delta_pit: Decimal,
    /// Net salary delta.
    pub delta_net: Decimal,
    /// Expense account code.
    pub expense_account_code: String,
    /// Insurance account code (`3383`, `3384`, or `3386`).
    pub insurance_account_code: String,
    /// Audit reason.
    pub reason: String,
    /// Server-assigned creation timestamp.
    pub created_at: DateTime<Utc>,
}

/// Builds balanced GL lines for a payroll adjustment delta.
pub fn build_payroll_adjustment_lines(
    req: &CreatePayrollAdjustmentRequest,
) -> Result<Vec<VoucherLineInput>, ApiError> {
    let total_cost_delta = req.delta_gross + req.delta_employer_ins;
    let total_liability_delta = req.delta_net + req.delta_employee_ins + req.delta_pit;
    if total_cost_delta != total_liability_delta {
        return Err(ApiError::UnprocessableEntity(
            "delta_gross + delta_employer_ins must equal delta_net + delta_employee_ins + delta_pit"
                .to_string(),
        ));
    }

    let exp_acc = req.expense_account_code.trim();
    if exp_acc.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "expense_account_code must not be empty".to_string(),
        ));
    }
    let ins_acc = req.insurance_account_code.trim();
    if !matches!(ins_acc, "3383" | "3384" | "3386") {
        return Err(ApiError::UnprocessableEntity(
            "insurance_account_code must be 3383, 3384, or 3386".to_string(),
        ));
    }

    let mut lines = Vec::new();
    let push_signed =
        |lines: &mut Vec<VoucherLineInput>, acc: &str, amt: Decimal, debit_pos: bool| {
            if amt == Decimal::ZERO {
                return;
            }
            let abs = amt.abs();
            let is_debit = if amt > Decimal::ZERO {
                debit_pos
            } else {
                !debit_pos
            };
            lines.push(VoucherLineInput {
                account_code: acc.to_string(),
                debit: if is_debit { abs } else { Decimal::ZERO },
                credit: if is_debit { Decimal::ZERO } else { abs },
            });
        };

    push_signed(&mut lines, exp_acc, total_cost_delta, true);
    push_signed(&mut lines, "334", req.delta_net, false);
    push_signed(
        &mut lines,
        ins_acc,
        req.delta_employer_ins + req.delta_employee_ins,
        false,
    );
    push_signed(&mut lines, "3335", req.delta_pit, false);

    validate_voucher_lines(&lines).map_err(|e| ApiError::UnprocessableEntity(e.to_string()))?;
    Ok(lines)
}

fn payload_matches(existing: &PayrollAdjustmentDto, req: &CreatePayrollAdjustmentRequest) -> bool {
    existing.period_code == req.period_code.trim()
        && existing.reference_period_code == req.reference_period_code.trim()
        && existing.delta_gross == req.delta_gross
        && existing.delta_employer_ins == req.delta_employer_ins
        && existing.delta_employee_ins == req.delta_employee_ins
        && existing.delta_pit == req.delta_pit
        && existing.delta_net == req.delta_net
        && existing.expense_account_code == req.expense_account_code.trim()
        && existing.insurance_account_code == req.insurance_account_code.trim()
        && existing.reason == req.reason.trim()
}

/// Lists non-destructive payroll adjustment runs for the active client.
#[get("/api/v1/payroll/adjustments")]
pub async fn list_payroll_adjustments(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, PayrollAdjustmentDto>(
        "SELECT id, period_code, reference_period_code, voucher_id,
                delta_gross, delta_employer_ins, delta_employee_ins, delta_pit, delta_net,
                expense_account_code, insurance_account_code, reason, created_at
         FROM payroll_adjustments
         WHERE company_id = $1
         ORDER BY id DESC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Posts a non-destructive payroll adjustment run and balanced GL voucher idempotently.
#[post("/api/v1/payroll/adjustments")]
pub async fn post_payroll_adjustment(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreatePayrollAdjustmentRequest>,
) -> Result<HttpResponse, ApiError> {
    let period_code = body.period_code.trim();
    let ref_period = body.reference_period_code.trim();
    let reason = body.reason.trim();
    let key = body.idempotency_key.trim();
    if period_code.is_empty() || ref_period.is_empty() || reason.is_empty() || key.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "period_code, reference_period_code, reason, and idempotency_key must not be empty"
                .to_string(),
        ));
    }

    let gl_lines = build_payroll_adjustment_lines(&body)?;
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

    if let Some(existing) = sqlx::query_as::<_, PayrollAdjustmentDto>(
        "SELECT id, period_code, reference_period_code, voucher_id,
                delta_gross, delta_employer_ins, delta_employee_ins, delta_pit, delta_net,
                expense_account_code, insurance_account_code, reason, created_at
         FROM payroll_adjustments
         WHERE company_id = $1 AND idempotency_key = $2",
    )
    .bind(&client.company_id)
    .bind(key)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        let _ = tx.rollback().await;
        if !payload_matches(&existing, &body) {
            return Err(ApiError::Conflict(
                "payroll adjustment idempotency_key already used with different payload"
                    .to_string(),
            ));
        }
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "adjustment": existing,
            "replayed": true
        })));
    }

    ensure_open_period(&mut tx, &client.company_id, period_end).await?;

    let ref_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM payroll_runs WHERE company_id = $1 AND period_code = $2",
    )
    .bind(&client.company_id)
    .bind(ref_period)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if ref_exists == 0 {
        return Err(ApiError::UnprocessableEntity(format!(
            "reference_period_code {ref_period} has no posted payroll_runs"
        )));
    }

    let (voucher, _) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        period_end,
        &format!("Điều chỉnh lương kỳ {ref_period} tại {period_code}: {reason}"),
        &format!("pay-adj-{key}"),
        &gl_lines,
    )
    .await?;

    let insert_res = sqlx::query_as::<_, PayrollAdjustmentDto>(
        "INSERT INTO payroll_adjustments (
            company_id, period_code, reference_period_code, voucher_id,
            delta_gross, delta_employer_ins, delta_employee_ins, delta_pit, delta_net,
            expense_account_code, insurance_account_code, reason, idempotency_key, created_by
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
         RETURNING id, period_code, reference_period_code, voucher_id,
                   delta_gross, delta_employer_ins, delta_employee_ins, delta_pit, delta_net,
                   expense_account_code, insurance_account_code, reason, created_at",
    )
    .bind(&client.company_id)
    .bind(period_code)
    .bind(ref_period)
    .bind(voucher.id)
    .bind(body.delta_gross)
    .bind(body.delta_employer_ins)
    .bind(body.delta_employee_ins)
    .bind(body.delta_pit)
    .bind(body.delta_net)
    .bind(body.expense_account_code.trim())
    .bind(body.insurance_account_code.trim())
    .bind(reason)
    .bind(key)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await;

    let adjustment = match insert_res {
        Ok(row) => row,
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            let _ = tx.rollback().await;
            let existing = sqlx::query_as::<_, PayrollAdjustmentDto>(
                "SELECT id, period_code, reference_period_code, voucher_id,
                        delta_gross, delta_employer_ins, delta_employee_ins, delta_pit, delta_net,
                        expense_account_code, insurance_account_code, reason, created_at
                 FROM payroll_adjustments
                 WHERE company_id = $1 AND idempotency_key = $2",
            )
            .bind(&client.company_id)
            .bind(key)
            .fetch_one(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
            if !payload_matches(&existing, &body) {
                return Err(ApiError::Conflict(
                    "payroll adjustment idempotency_key already used with different payload"
                        .to_string(),
                ));
            }
            return Ok(HttpResponse::Ok().json(serde_json::json!({
                "adjustment": existing,
                "replayed": true
            })));
        }
        Err(e) => return Err(ApiError::Internal(e.to_string())),
    };

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "adjustment": adjustment,
        "replayed": false
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(
        gross: i64,
        er_ins: i64,
        emp_ins: i64,
        pit: i64,
        net: i64,
    ) -> CreatePayrollAdjustmentRequest {
        CreatePayrollAdjustmentRequest {
            period_code: "2026-12".into(),
            reference_period_code: "2026-11".into(),
            delta_gross: Decimal::new(gross, 0),
            delta_employer_ins: Decimal::new(er_ins, 0),
            delta_employee_ins: Decimal::new(emp_ins, 0),
            delta_pit: Decimal::new(pit, 0),
            delta_net: Decimal::new(net, 0),
            expense_account_code: "642".into(),
            insurance_account_code: "3383".into(),
            reason: "Điều chỉnh thuế TNCN".into(),
            idempotency_key: "adj-test-1".into(),
        }
    }

    #[test]
    fn adjustment_lines_balance_positive_and_negative_deltas() {
        // PIT reduced by 447,500 -> Net increased by 447,500 (Dr 3335 / Cr 334)
        let lines = build_payroll_adjustment_lines(&req(0, 0, 0, -447_500, 447_500)).unwrap();
        let sum_dr: Decimal = lines.iter().map(|l| l.debit).sum();
        let sum_cr: Decimal = lines.iter().map(|l| l.credit).sum();
        assert_eq!(sum_dr, Decimal::new(447_500, 0));
        assert_eq!(sum_cr, Decimal::new(447_500, 0));
    }

    #[test]
    fn adjustment_lines_reject_unbalanced_or_zero_deltas() {
        assert!(build_payroll_adjustment_lines(&req(0, 0, 0, -100_000, 0)).is_err());
        assert!(build_payroll_adjustment_lines(&req(0, 0, 0, 0, 0)).is_err());
    }
}
