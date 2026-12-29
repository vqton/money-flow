//! Month-end Pre-Closing Health Check & Readiness Evaluation (Wave 10.12).

use crate::{
    accounting_core::context::ActiveClient,
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
    trading::periodic_costing::{compute_recalc_input_hash, load_periodic_cost_inputs},
};
use actix_web::{HttpResponse, get, web};
use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::PgPool;

/// Status of an individual pre-closing health check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HealthCheckStatus {
    /// Check passed.
    Pass,
    /// Non-blocking warning.
    Warning,
    /// Blocking issue; period cannot be closed until resolved.
    Blocked,
    /// Capability not available in current schema/data.
    NotAvailable,
}

/// Severity classification of a health check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HealthCheckSeverity {
    /// Prevents period closing when status is `BLOCKED`.
    Blocking,
    /// Advises accountant without blocking close.
    Warning,
    /// Informational or unavailable capability.
    Informational,
}

/// Overall period readiness state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OverallReadiness {
    /// No blocking issues; period may be closed.
    ReadyToClose,
    /// One or more blocking checks failed.
    Blocked,
    /// Period is already closed.
    Closed,
}

/// One deterministic pre-closing health check item.
#[derive(Debug, Clone, Serialize)]
pub struct HealthCheckItem {
    /// Stable check code.
    pub code: String,
    /// Human-readable check name.
    pub name: String,
    /// Check result status.
    pub status: HealthCheckStatus,
    /// Check severity.
    pub severity: HealthCheckSeverity,
    /// Explanation of result or discrepancy.
    pub message: String,
    /// Count of affected records.
    pub affected_count: i64,
    /// Relevant monetary amount or difference, if applicable.
    pub amount: Option<Decimal>,
    /// Suggested workspace navigation key, if applicable.
    pub action_path: Option<String>,
    /// Query/source evidence label.
    pub source: String,
}

/// Consolidated pre-closing health-check report for a company and accounting period.
#[derive(Debug, Clone, Serialize)]
pub struct PeriodHealthCheckDto {
    /// Client company Tax Code (MST).
    pub company_id: String,
    /// Accounting period code.
    pub period_code: String,
    /// Period start date.
    pub start_date: NaiveDate,
    /// Period end date.
    pub end_date: NaiveDate,
    /// Whether the period is currently closed.
    pub is_closed: bool,
    /// Timestamp when the period was closed, if closed.
    pub closed_at: Option<DateTime<Utc>>,
    /// Actor user ID who closed the period, if closed.
    pub closed_by: Option<i64>,
    /// Overall readiness summary.
    pub overall_readiness: OverallReadiness,
    /// Count of checks with status `BLOCKED`.
    pub blocking_count: usize,
    /// Count of checks with status `WARNING`.
    pub warning_count: usize,
    /// Count of checks with status `NOT_AVAILABLE`.
    pub unavailable_count: usize,
    /// Individual check items.
    pub checks: Vec<HealthCheckItem>,
    /// Server-side evaluation timestamp.
    pub generated_at: DateTime<Utc>,
}

/// Summarizes overall readiness and counts from individual check items.
pub fn summarize_checks(
    is_closed: bool,
    checks: &[HealthCheckItem],
) -> (OverallReadiness, usize, usize, usize) {
    let blocking_count = checks
        .iter()
        .filter(|c| c.status == HealthCheckStatus::Blocked)
        .count();
    let warning_count = checks
        .iter()
        .filter(|c| c.status == HealthCheckStatus::Warning)
        .count();
    let unavailable_count = checks
        .iter()
        .filter(|c| c.status == HealthCheckStatus::NotAvailable)
        .count();
    let readiness = if is_closed {
        OverallReadiness::Closed
    } else if blocking_count > 0 {
        OverallReadiness::Blocked
    } else {
        OverallReadiness::ReadyToClose
    };
    (readiness, blocking_count, warning_count, unavailable_count)
}

/// Evaluates all pre-closing health checks for `(company_id, period_code)` on the given connection.
/// Strictly read-only: never mutates vouchers, inventory, or periods.
pub async fn evaluate_period_health_check(
    conn: &mut sqlx::PgConnection,
    company_id: &str,
    period_code: &str,
) -> Result<PeriodHealthCheckDto, ApiError> {
    let period_row = sqlx::query_as::<
        _,
        (
            NaiveDate,
            NaiveDate,
            bool,
            Option<DateTime<Utc>>,
            Option<i64>,
        ),
    >(
        "SELECT start_date, end_date, is_closed, closed_at, closed_by
         FROM accounting_periods
         WHERE company_id = $1 AND period_code = $2",
    )
    .bind(company_id)
    .bind(period_code)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("period {period_code} not found")))?;

    let (start_date, end_date, is_closed, closed_at, closed_by) = period_row;
    let mut checks = Vec::with_capacity(9);

    // 1. GL Trial Balance & Posted Voucher Integrity (BLOCKING)
    let (period_debit, period_credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(l.debit), 0), COALESCE(SUM(l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE v.company_id = $1 AND v.period_code = $2 AND v.status IN ('POSTED', 'REVERSED')",
    )
    .bind(company_id)
    .bind(period_code)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let unbalanced_vouchers: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM (
             SELECT v.id
             FROM vouchers v
             LEFT JOIN voucher_lines l ON l.voucher_id = v.id AND l.company_id = v.company_id
             WHERE v.company_id = $1 AND v.period_code = $2 AND v.status IN ('POSTED', 'REVERSED')
             GROUP BY v.id
             HAVING COUNT(l.id) < 2
                 OR COALESCE(SUM(l.debit), 0) != COALESCE(SUM(l.credit), 0)
                 OR COALESCE(SUM(l.debit), 0) <= 0
         ) bad",
    )
    .bind(company_id)
    .bind(period_code)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let invalid_coa_refs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         LEFT JOIN chart_of_accounts c ON c.company_id = l.company_id AND c.account_code = l.account_code
         WHERE v.company_id = $1 AND v.period_code = $2 AND v.status IN ('POSTED', 'REVERSED')
           AND (c.account_code IS NULL OR c.is_active = FALSE)",
    )
    .bind(company_id)
    .bind(period_code)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (cum_debit, cum_credit): (Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(l.debit), 0), COALESCE(SUM(l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE v.company_id = $1 AND v.posting_date <= $2 AND v.status IN ('POSTED', 'REVERSED')",
    )
    .bind(company_id)
    .bind(end_date)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let gl_diff = period_debit - period_credit;
    let cum_diff = cum_debit - cum_credit;
    let gl_blocked = gl_diff != Decimal::ZERO
        || cum_diff != Decimal::ZERO
        || unbalanced_vouchers > 0
        || invalid_coa_refs > 0;
    let reported_diff = if gl_diff != Decimal::ZERO {
        gl_diff
    } else {
        cum_diff
    };
    checks.push(HealthCheckItem {
        code: "GL_TRIAL_BALANCE".to_string(),
        name: "Cân đối Sổ cái & Chứng từ".to_string(),
        status: if gl_blocked {
            HealthCheckStatus::Blocked
        } else {
            HealthCheckStatus::Pass
        },
        severity: HealthCheckSeverity::Blocking,
        message: if gl_blocked {
            format!(
                "Chênh lệch Nợ/Có kỳ {}: {}, lũy kế đến {}: {}, chứng từ lỗi: {}, tài khoản không hợp lệ: {}",
                period_code, gl_diff, end_date, cum_diff, unbalanced_vouchers, invalid_coa_refs
            )
        } else {
            format!(
                "Tổng Nợ = Tổng Có trong kỳ = {period_debit} VND; lũy kế đến {end_date} = {cum_debit} VND; toàn bộ chứng từ hợp lệ."
            )
        },
        affected_count: unbalanced_vouchers + invalid_coa_refs,
        amount: Some(reported_diff),
        action_path: Some("trial-balance".to_string()),
        source: "vouchers + voucher_lines + chart_of_accounts".to_string(),
    });

    // 2. Voucher Completeness (WARNING if empty period; schema has no DRAFT status)
    let posted_voucher_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vouchers
         WHERE company_id = $1 AND period_code = $2 AND status IN ('POSTED', 'REVERSED')",
    )
    .bind(company_id)
    .bind(period_code)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    checks.push(HealthCheckItem {
        code: "VOUCHER_COMPLETENESS".to_string(),
        name: "Tính đầy đủ chứng từ trong kỳ".to_string(),
        status: if posted_voucher_count == 0 {
            HealthCheckStatus::Warning
        } else {
            HealthCheckStatus::Pass
        },
        severity: HealthCheckSeverity::Warning,
        message: if posted_voucher_count == 0 {
            format!("Kỳ {period_code} chưa có chứng từ hạch toán nào.")
        } else {
            format!("Có {posted_voucher_count} chứng từ đã ghi sổ trong kỳ {period_code}.")
        },
        affected_count: posted_voucher_count,
        amount: None,
        action_path: Some("vouchers".to_string()),
        source: "vouchers".to_string(),
    });

    // 3. Inventory Reconciliation & Negative Stock (BLOCKING)
    let neg_stock_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM inventory_balances
         WHERE company_id = $1 AND (qty_on_hand < 0 OR total_value < 0)",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let inv_subledger: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(total_value), 0) FROM inventory_balances WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let inv_gl: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1
           AND v.status IN ('POSTED', 'REVERSED')
           AND (
               l.account_code LIKE '156%'
               OR l.account_code IN (SELECT DISTINCT gl_inventory_account FROM items WHERE company_id = $1)
           )",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let inv_diff = inv_subledger - inv_gl;
    let inv_blocked = neg_stock_count > 0 || inv_diff != Decimal::ZERO;
    checks.push(HealthCheckItem {
        code: "INVENTORY_RECONCILIATION".to_string(),
        name: "Đối chiếu Kho & Sổ cái 156".to_string(),
        status: if inv_blocked {
            HealthCheckStatus::Blocked
        } else {
            HealthCheckStatus::Pass
        },
        severity: HealthCheckSeverity::Blocking,
        message: if inv_blocked {
            format!(
                "Chênh lệch Kho ({inv_subledger}) vs TK 156 ({inv_gl}) = {inv_diff}; dòng âm kho: {neg_stock_count}."
            )
        } else {
            format!("Kho khớp Sổ cái TK 156 = {inv_subledger} VND.")
        },
        affected_count: neg_stock_count,
        amount: Some(inv_diff),
        action_path: Some("inventory-valuation".to_string()),
        source: "inventory_balances vs voucher_lines (156*)".to_string(),
    });

    // 4. Periodic Weighted-Average Costing Completion (BLOCKING when period has inventory activity)
    let period_movement_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM inventory_movements m
         LEFT JOIN vouchers v ON v.id = m.voucher_id AND v.company_id = m.company_id
         WHERE m.company_id = $1
           AND m.movement_date BETWEEN $2 AND $3
           AND m.movement_type IN ('RECEIPT', 'ISSUE', 'RETURN_OUT', 'RETURN_IN')
           AND (
               m.voucher_id IS NULL
               OR (v.status = 'POSTED' AND v.correction_type IS DISTINCT FROM 'FULL_REVERSAL')
           )",
    )
    .bind(company_id)
    .bind(start_date)
    .bind(end_date)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let costing_blocked = if period_movement_count == 0 {
        false
    } else {
        let inputs =
            load_periodic_cost_inputs(&mut *conn, company_id, start_date, end_date, period_code)
                .await?;
        let expected_hash = compute_recalc_input_hash(period_code, &inputs);
        let latest_hash: Option<String> = sqlx::query_scalar(
            "SELECT input_hash FROM inventory_cost_recalculations
             WHERE company_id = $1 AND period_code = $2
             ORDER BY run_no DESC LIMIT 1",
        )
        .bind(company_id)
        .bind(period_code)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        latest_hash.as_deref() != Some(expected_hash.as_str())
    };

    checks.push(HealthCheckItem {
        code: "PERIODIC_COSTING".to_string(),
        name: "Tính giá xuất kho bình quân cuối kỳ".to_string(),
        status: if costing_blocked {
            HealthCheckStatus::Blocked
        } else {
            HealthCheckStatus::Pass
        },
        severity: HealthCheckSeverity::Blocking,
        message: if period_movement_count == 0 {
            "Không có phát sinh nhập/xuất kho trong kỳ.".to_string()
        } else if costing_blocked {
            format!(
                "Kỳ {period_code} có {period_movement_count} phát sinh kho nhưng chưa chạy hoặc cần chạy lại tính giá bình quân gia quyền."
            )
        } else {
            format!("Đã hoàn tất tính giá bình quân gia quyền cho {period_movement_count} phát sinh kho.")
        },
        affected_count: period_movement_count,
        amount: None,
        action_path: Some("inventory-valuation".to_string()),
        source: "inventory_movements + inventory_cost_recalculations".to_string(),
    });

    // 5. AR Subledger vs GL 131 (BLOCKING)
    let ar_subledger: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(CASE WHEN direction = 'INCREASE' THEN amount ELSE -amount END), 0)
         FROM ar_ap_ledger WHERE company_id = $1 AND partner_type = 'CUSTOMER'",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ar_gl: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code LIKE '131%'",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ar_diff = ar_subledger - ar_gl;
    checks.push(HealthCheckItem {
        code: "AR_RECONCILIATION".to_string(),
        name: "Đối chiếu Công nợ phải thu (TK 131)".to_string(),
        status: if ar_diff != Decimal::ZERO {
            HealthCheckStatus::Blocked
        } else {
            HealthCheckStatus::Pass
        },
        severity: HealthCheckSeverity::Blocking,
        message: if ar_diff != Decimal::ZERO {
            format!(
                "Chênh lệch Sổ chi tiết 131 ({ar_subledger}) vs Sổ cái 131 ({ar_gl}) = {ar_diff}."
            )
        } else {
            format!("Công nợ phải thu khớp Sổ cái TK 131 = {ar_subledger} VND.")
        },
        affected_count: i64::from(ar_diff != Decimal::ZERO),
        amount: Some(ar_diff),
        action_path: Some("ar-ap-summary".to_string()),
        source: "ar_ap_ledger (CUSTOMER) vs voucher_lines (131*)".to_string(),
    });

    // 6. AP Subledger vs GL 331 (BLOCKING)
    let ap_subledger: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(CASE WHEN direction = 'INCREASE' THEN amount ELSE -amount END), 0)
         FROM ar_ap_ledger WHERE company_id = $1 AND partner_type = 'SUPPLIER'",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ap_gl: Decimal = sqlx::query_scalar(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code LIKE '331%'",
    )
    .bind(company_id)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ap_diff = ap_subledger - ap_gl;
    checks.push(HealthCheckItem {
        code: "AP_RECONCILIATION".to_string(),
        name: "Đối chiếu Công nợ phải trả (TK 331)".to_string(),
        status: if ap_diff != Decimal::ZERO {
            HealthCheckStatus::Blocked
        } else {
            HealthCheckStatus::Pass
        },
        severity: HealthCheckSeverity::Blocking,
        message: if ap_diff != Decimal::ZERO {
            format!(
                "Chênh lệch Sổ chi tiết 331 ({ap_subledger}) vs Sổ cái 331 ({ap_gl}) = {ap_diff}."
            )
        } else {
            format!("Công nợ phải trả khớp Sổ cái TK 331 = {ap_subledger} VND.")
        },
        affected_count: i64::from(ap_diff != Decimal::ZERO),
        amount: Some(ap_diff),
        action_path: Some("ar-ap-summary".to_string()),
        source: "ar_ap_ledger (SUPPLIER) vs voucher_lines (331*)".to_string(),
    });

    // 7. Cash & Bank External Statement Reconciliation (NOT_AVAILABLE — no statement import table)
    checks.push(HealthCheckItem {
        code: "CASH_BANK_RECONCILIATION".to_string(),
        name: "Đối chiếu Sao kê Ngân hàng (TK 111/112)".to_string(),
        status: HealthCheckStatus::NotAvailable,
        severity: HealthCheckSeverity::Informational,
        message: "Chưa có dữ liệu sao kê ngân hàng để đối chiếu tự động.".to_string(),
        affected_count: 0,
        amount: None,
        action_path: Some("cash-bank-list".to_string()),
        source: "bank_accounts (external statement not implemented)".to_string(),
    });

    // 8. Documents Completeness (WARNING — optional attachment metadata in current schema)
    let vouchers_without_docs: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vouchers v
         WHERE v.company_id = $1 AND v.period_code = $2 AND v.status = 'POSTED'
           AND NOT EXISTS (
               SELECT 1 FROM documents d
               WHERE d.company_id = v.company_id AND d.linked_voucher_id = v.id
           )",
    )
    .bind(company_id)
    .bind(period_code)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    checks.push(HealthCheckItem {
        code: "DOCUMENTS_COMPLETENESS".to_string(),
        name: "Hồ sơ & Chứng từ đính kèm".to_string(),
        status: if vouchers_without_docs > 0 {
            HealthCheckStatus::Warning
        } else {
            HealthCheckStatus::Pass
        },
        severity: HealthCheckSeverity::Warning,
        message: if vouchers_without_docs > 0 {
            format!("Có {vouchers_without_docs} chứng từ trong kỳ chưa đính kèm tệp gốc.")
        } else {
            "Tất cả chứng từ trong kỳ đã có tệp đính kèm.".to_string()
        },
        affected_count: vouchers_without_docs,
        amount: None,
        action_path: Some("documents".to_string()),
        source: "documents + vouchers".to_string(),
    });

    // 9. Period Integrity (BLOCKING)
    let out_of_range_vouchers: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM vouchers
         WHERE company_id = $1 AND period_code = $2 AND status IN ('POSTED', 'REVERSED')
           AND (posting_date < $3 OR posting_date > $4)",
    )
    .bind(company_id)
    .bind(period_code)
    .bind(start_date)
    .bind(end_date)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let period_bad = start_date > end_date || out_of_range_vouchers > 0;
    checks.push(HealthCheckItem {
        code: "PERIOD_INTEGRITY".to_string(),
        name: "Tính toàn vẹn Kỳ kế toán".to_string(),
        status: if period_bad {
            HealthCheckStatus::Blocked
        } else {
            HealthCheckStatus::Pass
        },
        severity: HealthCheckSeverity::Blocking,
        message: if period_bad {
            format!(
                "Kỳ {period_code} có {out_of_range_vouchers} chứng từ sai phạm vi ngày [{start_date}..{end_date}]."
            )
        } else if is_closed {
            format!("Kỳ {period_code} ({start_date}..{end_date}) đã khóa sổ.")
        } else {
            format!("Kỳ {period_code} ({start_date}..{end_date}) đang mở và hợp lệ.")
        },
        affected_count: out_of_range_vouchers,
        amount: None,
        action_path: Some("periods".to_string()),
        source: "accounting_periods + vouchers".to_string(),
    });

    // 10. P&L Closing Entries (5xx..8xx -> 911 -> 4212) (BLOCKING when unclosed P&L exists)
    let unclosed_pl_accounts: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM (
             SELECT l.account_code
             FROM voucher_lines l
             JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
             WHERE v.company_id = $1 AND v.period_code = $2 AND v.status IN ('POSTED', 'REVERSED')
               AND l.account_code ~ '^[5678]'
             GROUP BY l.account_code
             HAVING COALESCE(SUM(l.debit - l.credit), 0) != 0
         ) unclosed",
    )
    .bind(company_id)
    .bind(period_code)
    .fetch_one(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    checks.push(HealthCheckItem {
        code: "CLOSING_ENTRIES".to_string(),
        name: "Kết chuyển lãi lỗ cuối kỳ (911 → 4212)".to_string(),
        status: if unclosed_pl_accounts > 0 {
            HealthCheckStatus::Blocked
        } else {
            HealthCheckStatus::Pass
        },
        severity: HealthCheckSeverity::Blocking,
        message: if unclosed_pl_accounts > 0 {
            format!(
                "Còn {unclosed_pl_accounts} tài khoản doanh thu/chi phí (loại 5–8) chưa kết chuyển sang 911 → 4212."
            )
        } else {
            "Toàn bộ tài khoản doanh thu/chi phí trong kỳ đã được kết chuyển.".to_string()
        },
        affected_count: unclosed_pl_accounts,
        amount: None,
        action_path: Some("period-close".to_string()),
        source: "voucher_lines (5*..8*)".to_string(),
    });

    let (overall_readiness, blocking_count, warning_count, unavailable_count) =
        summarize_checks(is_closed, &checks);

    Ok(PeriodHealthCheckDto {
        company_id: company_id.to_string(),
        period_code: period_code.to_string(),
        start_date,
        end_date,
        is_closed,
        closed_at,
        closed_by,
        overall_readiness,
        blocking_count,
        warning_count,
        unavailable_count,
        checks,
        generated_at: Utc::now(),
    })
}

/// Read-only pre-closing health check endpoint for a specific accounting period.
#[get("/api/v1/accounting/periods/{period_code}/health-check")]
pub async fn get_period_health_check(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let period_code = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut conn = client
        .pool
        .acquire()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let dto = evaluate_period_health_check(&mut conn, &client.company_id, &period_code).await?;
    Ok(HttpResponse::Ok().json(dto))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_item(
        code: &str,
        status: HealthCheckStatus,
        severity: HealthCheckSeverity,
    ) -> HealthCheckItem {
        HealthCheckItem {
            code: code.to_string(),
            name: code.to_string(),
            status,
            severity,
            message: String::new(),
            affected_count: 0,
            amount: None,
            action_path: None,
            source: "test".to_string(),
        }
    }

    #[test]
    fn summarize_checks_classifies_ready_blocked_and_closed() {
        let ok_checks = vec![
            mk_item("GL", HealthCheckStatus::Pass, HealthCheckSeverity::Blocking),
            mk_item(
                "DOC",
                HealthCheckStatus::Warning,
                HealthCheckSeverity::Warning,
            ),
            mk_item(
                "BANK",
                HealthCheckStatus::NotAvailable,
                HealthCheckSeverity::Informational,
            ),
        ];
        assert_eq!(
            summarize_checks(false, &ok_checks),
            (OverallReadiness::ReadyToClose, 0, 1, 1)
        );
        assert_eq!(
            summarize_checks(true, &ok_checks),
            (OverallReadiness::Closed, 0, 1, 1)
        );

        let blocked = vec![
            mk_item(
                "GL",
                HealthCheckStatus::Blocked,
                HealthCheckSeverity::Blocking,
            ),
            mk_item(
                "DOC",
                HealthCheckStatus::Warning,
                HealthCheckSeverity::Warning,
            ),
        ];
        assert_eq!(
            summarize_checks(false, &blocked),
            (OverallReadiness::Blocked, 1, 1, 0)
        );
    }
}
