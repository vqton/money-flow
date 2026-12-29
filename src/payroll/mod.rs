//! Payroll & Statutory Social Insurance (`334`/`3382`/`3383`/`3384`/`3386`/`3335`) (Chặn 2C).

pub mod adjustments;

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

/// Computed payroll breakdown for one employee.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmployeePayrollCalc {
    /// Gross salary.
    pub gross: Decimal,
    /// Employee BHXH (8%).
    pub emp_bhxh: Decimal,
    /// Employee BHYT (1.5%).
    pub emp_bhyt: Decimal,
    /// Employee BHTN (1%).
    pub emp_bhtn: Decimal,
    /// Employer BHXH (17.5%).
    pub er_bhxh: Decimal,
    /// Employer BHYT (3%).
    pub er_bhyt: Decimal,
    /// Employer BHTN (1%).
    pub er_bhtn: Decimal,
    /// Employer KPCĐ (2%).
    pub er_kpcd: Decimal,
    /// Personal Income Tax (`3335`).
    pub pit: Decimal,
    /// Net take-home pay (`334`).
    pub net: Decimal,
}

impl EmployeePayrollCalc {
    /// Total employee insurance deduction (`10.5%`).
    pub fn total_employee_ins(&self) -> Decimal {
        self.emp_bhxh + self.emp_bhyt + self.emp_bhtn
    }

    /// Total employer insurance + trade union contribution (`23.5%`).
    pub fn total_employer_ins(&self) -> Decimal {
        self.er_bhxh + self.er_bhyt + self.er_bhtn + self.er_kpcd
    }
}

fn compute_brackets_pit(
    taxable_income: Decimal,
    brackets: &[(Decimal, Decimal)],
    top_rate: Decimal,
) -> Decimal {
    if taxable_income <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    let mut remaining = taxable_income;
    let mut tax = Decimal::ZERO;
    for &(width, rate) in brackets {
        if remaining <= Decimal::ZERO {
            break;
        }
        let slice = if remaining > width { width } else { remaining };
        tax += slice * rate;
        remaining -= slice;
    }
    if remaining > Decimal::ZERO {
        tax += remaining * top_rate;
    }
    tax.round_dp(0)
}

/// Computes progressive 7-bracket Vietnamese Personal Income Tax (PIT) per TT 111/2013/TT-BTC (through 2025).
pub fn compute_progressive_pit(taxable_income: Decimal) -> Decimal {
    let m = |million: i64| Decimal::new(million * 1_000_000, 0);
    let pct = |num: i64| Decimal::new(num, 2);

    let brackets: [(Decimal, Decimal); 6] = [
        (m(5), pct(5)),
        (m(5), pct(10)),
        (m(8), pct(15)),
        (m(14), pct(20)),
        (m(20), pct(25)),
        (m(28), pct(30)),
    ];
    compute_brackets_pit(taxable_income, &brackets, pct(35))
}

/// Computes progressive 5-bracket Vietnamese Personal Income Tax (PIT) per Law 109/2025/QH15 Art. 9 (from 2026).
pub fn compute_progressive_pit_2026(taxable_income: Decimal) -> Decimal {
    let m = |million: i64| Decimal::new(million * 1_000_000, 0);
    let pct = |num: i64| Decimal::new(num, 2);

    let brackets: [(Decimal, Decimal); 4] = [
        (m(10), pct(5)),
        (m(20), pct(10)),
        (m(30), pct(20)),
        (m(40), pct(30)),
    ];
    compute_brackets_pit(taxable_income, &brackets, pct(35))
}

/// Selects the 5-bracket (2026+) or 7-bracket (<=2025) PIT schedule.
pub fn compute_progressive_pit_for_schedule(
    taxable_income: Decimal,
    use_five_bracket_pit: bool,
) -> Decimal {
    if use_five_bracket_pit {
        compute_progressive_pit_2026(taxable_income)
    } else {
        compute_progressive_pit(taxable_income)
    }
}

/// 2026 statutory PIT personal deduction (VND/month).
pub const PIT_PERSONAL_DEDUCTION_2026: i64 = 15_500_000;
/// 2026 statutory PIT dependent deduction (VND/month).
pub const PIT_DEPENDENT_DEDUCTION_2026: i64 = 6_200_000;

/// Effective-dated payroll policy parameters resolved for a period end date.
#[derive(Debug, Clone, Copy)]
pub struct PayrollPolicy {
    /// Monthly personal deduction (e.g. `15,500,000` in 2026, `11,000,000` in 2025).
    pub personal_deduction: Decimal,
    /// Monthly dependent deduction (e.g. `6,200,000` in 2026, `4,400,000` in 2025).
    pub dependent_deduction: Decimal,
    /// Maximum BHXH/BHYT contribution base (`20 * INSURANCE_BASE_REF_SALARY`).
    pub insurance_cap: Decimal,
    /// Maximum BHTN contribution base (`20 * REGIONAL_MIN_WAGE_{1..4}`).
    pub unemployment_cap: Decimal,
    /// `true` for 2026+ 5-bracket PIT (Law 109/2025/QH15 Art. 9); `false` for <= 2025 7-bracket PIT.
    pub use_five_bracket_pit: bool,
}

impl Default for PayrollPolicy {
    fn default() -> Self {
        Self {
            personal_deduction: Decimal::new(PIT_PERSONAL_DEDUCTION_2026, 0),
            dependent_deduction: Decimal::new(PIT_DEPENDENT_DEDUCTION_2026, 0),
            insurance_cap: Decimal::new(46_800_000, 0),
            unemployment_cap: Decimal::new(106_200_000, 0),
            use_five_bracket_pit: true,
        }
    }
}

/// Loads `PayrollPolicy` effective on `as_of` for `wage_region` (`1..=4`) from Control Plane `statutory_policy_params`.
pub async fn load_payroll_policy_for_date_and_region(
    control_pool: &PgPool,
    as_of: NaiveDate,
    wage_region: i16,
) -> Result<PayrollPolicy, ApiError> {
    use crate::firm::policy_params::resolve_policy_value;
    if !(1..=4).contains(&wage_region) {
        return Err(ApiError::UnprocessableEntity(
            "wage_region must be between 1 and 4".to_string(),
        ));
    }
    let pit_2026_start = NaiveDate::from_ymd_opt(2026, 1, 1).expect("valid 2026-01-01 date");
    let min_wage_key = format!("REGIONAL_MIN_WAGE_{wage_region}");
    let (
        personal_deduction,
        dependent_deduction,
        ref_salary,
        cap_mult,
        regional_min_wage,
        bhtn_mult,
    ) = tokio::try_join!(
        resolve_policy_value(control_pool, "PIT_PERSONAL_DEDUCTION", as_of),
        resolve_policy_value(control_pool, "PIT_DEPENDENT_DEDUCTION", as_of),
        resolve_policy_value(control_pool, "INSURANCE_BASE_REF_SALARY", as_of),
        resolve_policy_value(control_pool, "INSURANCE_CAP_MULTIPLIER", as_of),
        resolve_policy_value(control_pool, &min_wage_key, as_of),
        resolve_policy_value(control_pool, "UNEMPLOYMENT_CAP_MULTIPLIER", as_of),
    )?;
    Ok(PayrollPolicy {
        personal_deduction,
        dependent_deduction,
        insurance_cap: (ref_salary * cap_mult).round_dp(0),
        unemployment_cap: (regional_min_wage * bhtn_mult).round_dp(0),
        use_five_bracket_pit: as_of >= pit_2026_start,
    })
}

/// Loads `PayrollPolicy` effective on `as_of` (Region I default) from Control Plane `statutory_policy_params`.
pub async fn load_payroll_policy_for_date(
    control_pool: &PgPool,
    as_of: NaiveDate,
) -> Result<PayrollPolicy, ApiError> {
    load_payroll_policy_for_date_and_region(control_pool, as_of, 1).await
}

/// Computes statutory Vietnamese payroll deductions & employer contributions using an explicit `PayrollPolicy`.
pub fn calculate_employee_payroll_with_policy(
    gross: Decimal,
    insurance_base: Decimal,
    dependents_count: i32,
    policy: PayrollPolicy,
) -> EmployeePayrollCalc {
    let pct = |num: i64, scale: u32| Decimal::new(num, scale);
    let cap_base = |cap: Decimal| {
        if cap > Decimal::ZERO && insurance_base > cap {
            cap
        } else {
            insurance_base
        }
    };
    let capped_ins_base = cap_base(policy.insurance_cap);
    let capped_bhtn_base = cap_base(policy.unemployment_cap);

    let emp_bhxh = (capped_ins_base * pct(8, 2)).round_dp(0);
    let emp_bhyt = (capped_ins_base * pct(15, 3)).round_dp(0);
    let emp_bhtn = (capped_bhtn_base * pct(1, 2)).round_dp(0);

    let er_bhxh = (capped_ins_base * pct(175, 3)).round_dp(0);
    let er_bhyt = (capped_ins_base * pct(3, 2)).round_dp(0);
    let er_bhtn = (capped_bhtn_base * pct(1, 2)).round_dp(0);
    let er_kpcd = (capped_ins_base * pct(2, 2)).round_dp(0);

    let emp_ins = emp_bhxh + emp_bhyt + emp_bhtn;
    let dependent_deduction = policy.dependent_deduction * Decimal::from(dependents_count.max(0));
    let taxable =
        (gross - emp_ins - policy.personal_deduction - dependent_deduction).max(Decimal::ZERO);
    let pit = compute_progressive_pit_for_schedule(taxable, policy.use_five_bracket_pit);
    let net = (gross - emp_ins - pit).max(Decimal::ZERO);

    EmployeePayrollCalc {
        gross,
        emp_bhxh,
        emp_bhyt,
        emp_bhtn,
        er_bhxh,
        er_bhyt,
        er_bhtn,
        er_kpcd,
        pit,
        net,
    }
}

/// Computes statutory Vietnamese payroll deductions & employer contributions using 2026 default policy.
pub fn calculate_employee_payroll(
    gross: Decimal,
    insurance_base: Decimal,
    dependents_count: i32,
) -> EmployeePayrollCalc {
    calculate_employee_payroll_with_policy(
        gross,
        insurance_base,
        dependents_count,
        PayrollPolicy::default(),
    )
}

/// Request payload to run monthly payroll (`334`/`338`/`3335`).
#[derive(Debug, Deserialize)]
pub struct RunPayrollRequest {
    /// Accounting period code (e.g. `2026-01`).
    pub period_code: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
}

/// Payroll run summary DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct PayrollRunDto {
    /// Internal run ID.
    pub id: i64,
    /// Period code.
    pub period_code: String,
    /// Linked GL voucher ID.
    pub voucher_id: i64,
    /// Total gross salary.
    pub total_gross: Decimal,
    /// Total employer insurance + KPCĐ (`23.5%`).
    pub total_employer_ins: Decimal,
    /// Total employee insurance (`10.5%`).
    pub total_employee_ins: Decimal,
    /// Total PIT (`3335`).
    pub total_pit: Decimal,
    /// Total net payable (`334`).
    pub total_net: Decimal,
}

/// Lists payroll runs (optionally filtered by `period_code`).
#[get("/api/v1/payroll/runs")]
pub async fn list_payroll_runs(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let period_filter = query
        .get("period_code")
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let rows = sqlx::query_as::<_, PayrollRunDto>(
        "SELECT id, period_code, voucher_id, total_gross, total_employer_ins, total_employee_ins, total_pit, total_net
         FROM payroll_runs
         WHERE company_id = $1 AND ($2::TEXT IS NULL OR period_code = $2)
         ORDER BY id DESC",
    )
    .bind(&client.company_id)
    .bind(period_filter)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Runs monthly payroll for all active employees and posts a balanced GL voucher (`334`/`338*`/`3335`) idempotently.
#[post("/api/v1/payroll/runs")]
pub async fn run_payroll(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<RunPayrollRequest>,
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

    if let Some((existing, existing_key)) = sqlx::query_as::<_, (i64, String)>(
        "SELECT id, idempotency_key FROM payroll_runs WHERE company_id = $1 AND period_code = $2",
    )
    .bind(&client.company_id)
    .bind(period_code)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        if existing_key != key {
            let _ = tx.rollback().await;
            return Err(ApiError::Conflict(format!(
                "payroll for period {period_code} already ran with a different idempotency_key"
            )));
        }
        let run = sqlx::query_as::<_, PayrollRunDto>(
            "SELECT id, period_code, voucher_id, total_gross, total_employer_ins, total_employee_ins, total_pit, total_net
             FROM payroll_runs WHERE id = $1",
        )
        .bind(existing)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "run": run,
            "replayed": true
        })));
    }

    ensure_open_period(&mut tx, &client.company_id, period_end).await?;

    let employees = sqlx::query_as::<_, (i64, Decimal, Decimal, i32, String)>(
        "SELECT e.id, e.base_salary, e.insurance_salary, e.dependents_count,
                COALESCE(d.default_expense_account, '642') AS exp_acc
         FROM employees e
         LEFT JOIN departments d ON d.id = e.department_id AND d.company_id = e.company_id
         WHERE e.company_id = $1 AND e.is_active = TRUE AND e.base_salary > 0
         ORDER BY e.id ASC",
    )
    .bind(&client.company_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if employees.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "no active employees with base_salary > 0".to_string(),
        ));
    }

    let mut expense_by_acc: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut total_gross = Decimal::ZERO;
    let mut total_er_ins = Decimal::ZERO;
    let mut total_emp_ins = Decimal::ZERO;
    let mut total_pit = Decimal::ZERO;
    let mut total_net = Decimal::ZERO;
    let mut sum_3383 = Decimal::ZERO;
    let mut sum_3384 = Decimal::ZERO;
    let mut sum_3386 = Decimal::ZERO;
    let mut sum_3382 = Decimal::ZERO;

    let wage_region: i16 =
        sqlx::query_scalar("SELECT wage_region FROM company_profile WHERE company_id = $1")
            .bind(&client.company_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
            .unwrap_or(1);

    let policy =
        load_payroll_policy_for_date_and_region(control_pool.get_ref(), period_end, wage_region)
            .await?;

    let mut computed_lines = Vec::with_capacity(employees.len());
    for (emp_id, base_sal, ins_sal, deps, exp_acc) in employees {
        let calc = calculate_employee_payroll_with_policy(base_sal, ins_sal, deps, policy);
        if calc.total_employee_ins() + calc.pit > calc.gross {
            return Err(ApiError::UnprocessableEntity(format!(
                "employee {emp_id} statutory deductions exceed gross salary"
            )));
        }
        *expense_by_acc.entry(exp_acc).or_insert(Decimal::ZERO) +=
            calc.gross + calc.total_employer_ins();

        total_gross += calc.gross;
        total_er_ins += calc.total_employer_ins();
        total_emp_ins += calc.total_employee_ins();
        total_pit += calc.pit;
        total_net += calc.net;

        sum_3383 += calc.emp_bhxh + calc.er_bhxh;
        sum_3384 += calc.emp_bhyt + calc.er_bhyt;
        sum_3386 += calc.emp_bhtn + calc.er_bhtn;
        sum_3382 += calc.er_kpcd;

        computed_lines.push((emp_id, calc));
    }

    let mut gl_lines: Vec<VoucherLineInput> = Vec::new();
    for (acc, amt) in expense_by_acc {
        if amt > Decimal::ZERO {
            gl_lines.push(VoucherLineInput {
                account_code: acc,
                debit: amt,
                credit: Decimal::ZERO,
            });
        }
    }
    for (acc, amt) in [
        ("334", total_net),
        ("3383", sum_3383),
        ("3384", sum_3384),
        ("3386", sum_3386),
        ("3382", sum_3382),
        ("3335", total_pit),
    ] {
        if amt > Decimal::ZERO {
            gl_lines.push(VoucherLineInput {
                account_code: acc.to_string(),
                debit: Decimal::ZERO,
                credit: amt,
            });
        }
    }

    let (voucher, _) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        period_end,
        &format!("Bảng lương và trích theo lương kỳ {period_code}"),
        &body.idempotency_key,
        &gl_lines,
    )
    .await?;

    let run = sqlx::query_as::<_, PayrollRunDto>(
        "INSERT INTO payroll_runs (company_id, period_code, voucher_id, idempotency_key, total_gross, total_employer_ins, total_employee_ins, total_pit, total_net)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING id, period_code, voucher_id, total_gross, total_employer_ins, total_employee_ins, total_pit, total_net",
    )
    .bind(&client.company_id)
    .bind(period_code)
    .bind(voucher.id)
    .bind(key)
    .bind(total_gross)
    .bind(total_er_ins)
    .bind(total_emp_ins)
    .bind(total_pit)
    .bind(total_net)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    for (emp_id, calc) in computed_lines {
        sqlx::query(
            "INSERT INTO payroll_lines (payroll_run_id, company_id, employee_id, gross_salary, employee_ins, employer_ins, pit_amount, net_salary)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(run.id)
        .bind(&client.company_id)
        .bind(emp_id)
        .bind(calc.gross)
        .bind(calc.total_employee_ins())
        .bind(calc.total_employer_ins())
        .bind(calc.pit)
        .bind(calc.net)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "run": run,
        "replayed": false
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payroll_calculation_balances_zero_sum() {
        let calc =
            calculate_employee_payroll(Decimal::new(30_000_000, 0), Decimal::new(20_000_000, 0), 1);
        // Employee ins: 10.5% * 20M = 2.1M; Taxable: 30M - 2.1M - 15.5M - 6.2M = 6.2M;
        // 2026 5-bracket PIT = 5% * 6.2M = 310k; Net = 30M - 2.1M - 310k = 27.59M
        assert_eq!(calc.total_employee_ins(), Decimal::new(2_100_000, 0));
        assert_eq!(calc.total_employer_ins(), Decimal::new(4_700_000, 0));
        assert_eq!(calc.pit, Decimal::new(310_000, 0));
        assert_eq!(calc.net, Decimal::new(27_590_000, 0));
        assert_eq!(
            calc.gross + calc.total_employer_ins(),
            calc.net + calc.total_employee_ins() + calc.total_employer_ins() + calc.pit
        );
    }

    #[test]
    fn pit_2026_five_bracket_thresholds_and_nv003_match_law_109_2025() {
        let m = |million: i64| Decimal::new(million * 1_000_000, 0);
        assert_eq!(compute_progressive_pit_2026(Decimal::ZERO), Decimal::ZERO);
        assert_eq!(
            compute_progressive_pit_2026(m(10)),
            Decimal::new(500_000, 0)
        );
        assert_eq!(
            compute_progressive_pit_2026(m(30)),
            Decimal::new(2_500_000, 0)
        );
        assert_eq!(
            compute_progressive_pit_2026(m(60)),
            Decimal::new(8_500_000, 0)
        );
        assert_eq!(
            compute_progressive_pit_2026(m(100)),
            Decimal::new(20_500_000, 0)
        );
        assert_eq!(
            compute_progressive_pit_2026(m(110)),
            Decimal::new(24_000_000, 0)
        );

        // NV-003: gross 45M, insurance base 30M, 2 dependents -> taxable 13.95M -> PIT 895,000
        let nv003 =
            calculate_employee_payroll(Decimal::new(45_000_000, 0), Decimal::new(30_000_000, 0), 2);
        assert_eq!(nv003.pit, Decimal::new(895_000, 0));
    }

    #[test]
    fn payroll_policy_switches_between_2025_and_2026_and_caps_insurance() {
        let policy_2025 = PayrollPolicy {
            personal_deduction: Decimal::new(11_000_000, 0),
            dependent_deduction: Decimal::new(4_400_000, 0),
            insurance_cap: Decimal::new(46_800_000, 0),
            unemployment_cap: Decimal::new(99_200_000, 0),
            use_five_bracket_pit: false,
        };
        let c25 = calculate_employee_payroll_with_policy(
            Decimal::new(60_000_000, 0),
            Decimal::new(60_000_000, 0),
            0,
            policy_2025,
        );
        // 2025 Region I: BHXH+BHYT capped at 46.8M (3,744,000 + 702,000), BHTN on 60M (600,000) -> 5,046,000
        assert_eq!(c25.emp_bhxh, Decimal::new(3_744_000, 0));
        assert_eq!(c25.emp_bhyt, Decimal::new(702_000, 0));
        assert_eq!(c25.emp_bhtn, Decimal::new(600_000, 0));
        assert_eq!(c25.total_employee_ins(), Decimal::new(5_046_000, 0));

        // 2026 Region I: BHTN capped at 106.2M (20 * 5.31M) when insurance_base = 120M
        let c26_high = calculate_employee_payroll_with_policy(
            Decimal::new(120_000_000, 0),
            Decimal::new(120_000_000, 0),
            0,
            PayrollPolicy::default(),
        );
        assert_eq!(c26_high.emp_bhtn, Decimal::new(1_062_000, 0));
        assert_eq!(c26_high.er_bhtn, Decimal::new(1_062_000, 0));

        let c26 = calculate_employee_payroll_with_policy(
            Decimal::new(60_000_000, 0),
            Decimal::new(60_000_000, 0),
            0,
            PayrollPolicy::default(),
        );
        // 2026 personal deduction (15.5M) and 5-bracket PIT produce lower PIT than 2025
        assert!(c26.pit < c25.pit);
    }
}
