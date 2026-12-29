//! Statement of Financial Position (`B 01-DN`) per Circular 99/2025/TT-BTC & VAS 21.

use crate::{
    accounting_core::context::ActiveClient,
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
    reporting::{
        AsOfQuery, check_balance_sheet_equilibrium, form_codes_for_regime, load_client_regime_code,
    },
};
use actix_web::{HttpResponse, get, web};
use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::PgPool;

/// Single statutory line item on `B 01-DN` with opening and closing columns.
#[derive(Debug, Clone, Serialize)]
pub struct BalanceSheetLineDto {
    /// Circular 99/2025/TT-BTC line code (e.g., `100`, `110`, `131`, `132`, `311`, `312`, `440`).
    pub code: String,
    /// Vietnamese statutory line name.
    pub name_vi: String,
    /// Opening balance (start of fiscal year).
    pub opening_amount: Decimal,
    /// Closing balance (`as_of`).
    pub closing_amount: Decimal,
}

/// Statement of Financial Position (`B 01-DN` / `B01a-DNN`) DTO.
#[derive(Debug, Serialize)]
pub struct BalanceSheetDto {
    /// Accounting regime code (`TT99_2025` or `TT133_2016`).
    pub regime_code: String,
    /// Statutory form code (`B 01-DN` or `B01a-DNN`).
    pub form_code: String,
    /// Cut-off date (`YYYY-MM-DD`).
    pub as_of: NaiveDate,
    /// Fiscal year start date (`YYYY-MM-DD`).
    pub fiscal_year_start: NaiveDate,
    /// Total Assets (`270`).
    pub total_assets: Decimal,
    /// Total Liabilities (`300`).
    pub total_liabilities: Decimal,
    /// Total Equity (`400`).
    pub total_equity: Decimal,
    /// Whether `total_assets == total_liabilities + total_equity`.
    pub is_balanced: bool,
    /// Statutory `B 01-DN` line items (`100`..`440`).
    pub lines: Vec<BalanceSheetLineDto>,
}

/// Computes the fiscal year start date containing `as_of`.
pub fn fiscal_year_start_for(as_of: NaiveDate, start_month: i16) -> NaiveDate {
    let m = u32::try_from(start_month.clamp(1, 12)).unwrap_or(1);
    let y = if as_of.month() >= m {
        as_of.year()
    } else {
        as_of.year() - 1
    };
    NaiveDate::from_ymd_opt(y, m, 1).unwrap_or(as_of)
}

#[derive(Debug, Default)]
struct B01Snapshot {
    cash_110: Decimal,
    ar_131: Decimal,
    sup_adv_132: Decimal,
    other_rec_136: Decimal,
    inv_140: Decimal,
    other_cur_150: Decimal,
    fa_cost_221: Decimal,
    fa_depr_223: Decimal,
    other_long_260: Decimal,
    ap_311: Decimal,
    cust_adv_312: Decimal,
    tax_313: Decimal,
    payroll_314: Decimal,
    other_pay_319: Decimal,
    loans_320: Decimal,
    capital_411: Decimal,
    retained_421: Decimal,
    total_assets: Decimal,
    total_liabilities: Decimal,
    total_equity: Decimal,
}

/// Classifies per-partner `ar_ap_ledger` balances into non-netted `(asset_or_ap, advance)` totals
/// and reconciles any manual JV residual against `gl_net`.
pub fn split_non_netted_partner(partner_nets: &[Decimal], gl_net: Decimal) -> (Decimal, Decimal) {
    let mut main_sum = Decimal::ZERO;
    let mut adv_sum = Decimal::ZERO;
    for &n in partner_nets {
        if n >= Decimal::ZERO {
            main_sum += n;
        } else {
            adv_sum += -n;
        }
    }
    let residual = gl_net - (main_sum - adv_sum);
    if residual >= Decimal::ZERO {
        main_sum += residual;
    } else {
        adv_sum += -residual;
    }
    (main_sum, adv_sum)
}

async fn load_b01_snapshot(
    pool: &PgPool,
    company_id: &str,
    cut_off: NaiveDate,
    opening_as_of: Option<NaiveDate>,
) -> Result<B01Snapshot, ApiError> {
    let date_cond = if opening_as_of.is_some() {
        "(v.posting_date < $2 OR (v.posting_date <= $3 AND EXISTS (
             SELECT 1 FROM audit_logs a
             WHERE a.company_id = v.company_id
               AND a.entity_type = 'voucher'
               AND a.entity_id = v.id::text
               AND a.action = 'OPENING_BALANCES'
         )))"
    } else {
        "v.posting_date <= $2"
    };
    let as_of_param = opening_as_of.unwrap_or(cut_off);

    let gl_rows = sqlx::query_as::<_, (String, Decimal)>(&format!(
        "SELECT l.account_code, COALESCE(SUM(l.debit - l.credit), 0) AS net_dr
             FROM voucher_lines l
             JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
             WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND {date_cond}
             GROUP BY l.account_code"
    ))
    .bind(company_id)
    .bind(cut_off)
    .bind(as_of_param)
    .fetch_all(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let cust_nets = sqlx::query_scalar::<_, Decimal>(&format!(
        "SELECT COALESCE(SUM(CASE WHEN l.direction = 'INCREASE' THEN l.amount ELSE -l.amount END), 0)
         FROM ar_ap_ledger l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND l.partner_type = 'CUSTOMER'
           AND v.status IN ('POSTED', 'REVERSED') AND {date_cond}
         GROUP BY l.partner_id"
    ))
    .bind(company_id)
    .bind(cut_off)
    .bind(as_of_param)
    .fetch_all(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let sup_nets = sqlx::query_scalar::<_, Decimal>(&format!(
        "SELECT COALESCE(SUM(CASE WHEN l.direction = 'INCREASE' THEN l.amount ELSE -l.amount END), 0)
         FROM ar_ap_ledger l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND l.partner_type = 'SUPPLIER'
           AND v.status IN ('POSTED', 'REVERSED') AND {date_cond}
         GROUP BY l.partner_id"
    ))
    .bind(company_id)
    .bind(cut_off)
    .bind(as_of_param)
    .fetch_all(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut snap = B01Snapshot::default();
    let mut gl_131 = Decimal::ZERO;
    let mut gl_331 = Decimal::ZERO;

    for (acc, net_dr) in gl_rows {
        let net_cr = -net_dr;
        if acc.starts_with("111") || acc.starts_with("112") || acc.starts_with("113") {
            snap.cash_110 += net_dr;
        } else if acc.starts_with("131") {
            gl_131 += net_dr;
        } else if acc.starts_with("138") || acc.starts_with("141") {
            snap.other_rec_136 += net_dr;
        } else if acc.starts_with("15") {
            snap.inv_140 += net_dr;
        } else if acc.starts_with("133") || acc.starts_with("242") || acc.starts_with("1") {
            snap.other_cur_150 += net_dr;
        } else if acc.starts_with("211") || acc.starts_with("212") || acc.starts_with("213") {
            snap.fa_cost_221 += net_dr;
        } else if acc.starts_with("214") {
            snap.fa_depr_223 += net_dr;
        } else if acc.starts_with("2") {
            snap.other_long_260 += net_dr;
        } else if acc.starts_with("331") {
            gl_331 += net_cr;
        } else if acc.starts_with("333") {
            snap.tax_313 += net_cr;
        } else if acc.starts_with("334") {
            snap.payroll_314 += net_cr;
        } else if acc.starts_with("341") {
            snap.loans_320 += net_cr;
        } else if acc.starts_with("3") {
            snap.other_pay_319 += net_cr;
        } else if acc.starts_with("411") {
            snap.capital_411 += net_cr;
        } else if acc.starts_with('4')
            || acc.starts_with('5')
            || acc.starts_with('6')
            || acc.starts_with('7')
            || acc.starts_with('8')
            || acc.starts_with('9')
        {
            snap.retained_421 += net_cr;
        }
    }

    let (ar_131, cust_adv_312) = split_non_netted_partner(&cust_nets, gl_131);
    let (ap_311, sup_adv_132) = split_non_netted_partner(&sup_nets, gl_331);
    snap.ar_131 = ar_131;
    snap.cust_adv_312 = cust_adv_312;
    snap.ap_311 = ap_311;
    snap.sup_adv_132 = sup_adv_132;

    let short_assets = snap.cash_110
        + snap.ar_131
        + snap.sup_adv_132
        + snap.other_rec_136
        + snap.inv_140
        + snap.other_cur_150;
    let long_assets = snap.fa_cost_221 + snap.fa_depr_223 + snap.other_long_260;
    snap.total_assets = short_assets + long_assets;
    snap.total_liabilities = snap.ap_311
        + snap.cust_adv_312
        + snap.tax_313
        + snap.payroll_314
        + snap.other_pay_319
        + snap.loans_320;
    snap.total_equity = snap.capital_411 + snap.retained_421;
    Ok(snap)
}

fn line(code: &str, name_vi: &str, opening: Decimal, closing: Decimal) -> BalanceSheetLineDto {
    BalanceSheetLineDto {
        code: code.to_string(),
        name_vi: name_vi.to_string(),
        opening_amount: opening,
        closing_amount: closing,
    }
}

/// Computes Statement of Financial Position (`B 01-DN`) as of a cut-off date.
pub async fn compute_balance_sheet_for_date(
    pool: &PgPool,
    company_id: &str,
    as_of: NaiveDate,
) -> Result<BalanceSheetDto, ApiError> {
    let start_month: i16 = sqlx::query_scalar(
        "SELECT fiscal_year_start_month FROM company_profile WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .unwrap_or(1);

    let fy_start = fiscal_year_start_for(as_of, start_month);
    let (open, close) = tokio::try_join!(
        load_b01_snapshot(pool, company_id, fy_start, Some(as_of)),
        load_b01_snapshot(pool, company_id, as_of, None),
    )?;

    let open_short = open.cash_110
        + open.ar_131
        + open.sup_adv_132
        + open.other_rec_136
        + open.inv_140
        + open.other_cur_150;
    let close_short = close.cash_110
        + close.ar_131
        + close.sup_adv_132
        + close.other_rec_136
        + close.inv_140
        + close.other_cur_150;
    let open_rec = open.ar_131 + open.sup_adv_132 + open.other_rec_136;
    let close_rec = close.ar_131 + close.sup_adv_132 + close.other_rec_136;
    let open_fa = open.fa_cost_221 + open.fa_depr_223;
    let close_fa = close.fa_cost_221 + close.fa_depr_223;
    let open_long = open_fa + open.other_long_260;
    let close_long = close_fa + close.other_long_260;

    let regime_code = load_client_regime_code(pool, company_id).await?;
    let (form_code, _) = form_codes_for_regime(&regime_code);
    let (total_assets_code, liab_code, equity_code, total_resources_code) =
        if regime_code == "TT133_2016" {
            ("300", "400", "500", "600")
        } else {
            ("270", "300", "400", "440")
        };

    let lines = vec![
        line("100", "A. TÀI SẢN NGẮN HẠN", open_short, close_short),
        line(
            "110",
            "I. Tiền và các khoản tương đương tiền",
            open.cash_110,
            close.cash_110,
        ),
        line(
            "130",
            "III. Các khoản phải thu ngắn hạn",
            open_rec,
            close_rec,
        ),
        line(
            "131",
            "1. Phải thu ngắn hạn của khách hàng",
            open.ar_131,
            close.ar_131,
        ),
        line(
            "132",
            "2. Trả trước cho người bán ngắn hạn",
            open.sup_adv_132,
            close.sup_adv_132,
        ),
        line(
            "136",
            "6. Phải thu ngắn hạn khác",
            open.other_rec_136,
            close.other_rec_136,
        ),
        line("140", "IV. Hàng tồn kho", open.inv_140, close.inv_140),
        line(
            "150",
            "V. Tài sản ngắn hạn khác",
            open.other_cur_150,
            close.other_cur_150,
        ),
        line("200", "B. TÀI SẢN DÀI HẠN", open_long, close_long),
        line("220", "II. Tài sản cố định", open_fa, close_fa),
        line(
            "221",
            "- Nguyên giá TSCĐ",
            open.fa_cost_221,
            close.fa_cost_221,
        ),
        line(
            "223",
            "- Giá trị hao mòn lũy kế",
            open.fa_depr_223,
            close.fa_depr_223,
        ),
        line(
            "260",
            "VI. Tài sản dài hạn khác",
            open.other_long_260,
            close.other_long_260,
        ),
        line(
            total_assets_code,
            "TỔNG CỘNG TÀI SẢN",
            open.total_assets,
            close.total_assets,
        ),
        line(
            liab_code,
            "C. NỢ PHẢI TRẢ",
            open.total_liabilities,
            close.total_liabilities,
        ),
        line(
            "310",
            "I. Nợ ngắn hạn",
            open.total_liabilities,
            close.total_liabilities,
        ),
        line(
            "311",
            "1. Phải trả người bán ngắn hạn",
            open.ap_311,
            close.ap_311,
        ),
        line(
            "312",
            "2. Người mua trả tiền trước ngắn hạn",
            open.cust_adv_312,
            close.cust_adv_312,
        ),
        line(
            "313",
            "3. Thuế và các khoản phải nộp Nhà nước",
            open.tax_313,
            close.tax_313,
        ),
        line(
            "314",
            "4. Phải trả người lao động",
            open.payroll_314,
            close.payroll_314,
        ),
        line(
            "319",
            "9. Phải trả ngắn hạn khác",
            open.other_pay_319,
            close.other_pay_319,
        ),
        line(
            "320",
            "10. Vay và nợ thuê tài chính ngắn hạn",
            open.loans_320,
            close.loans_320,
        ),
        line(
            equity_code,
            "D. VỐN CHỦ SỞ HỮU",
            open.total_equity,
            close.total_equity,
        ),
        line(
            "411",
            "1. Vốn góp của chủ sở hữu",
            open.capital_411,
            close.capital_411,
        ),
        line(
            "421",
            "11. Lợi nhuận sau thuế chưa phân phối",
            open.retained_421,
            close.retained_421,
        ),
        line(
            total_resources_code,
            "TỔNG CỘNG NGUỒN VỐN",
            open.total_liabilities + open.total_equity,
            close.total_liabilities + close.total_equity,
        ),
    ];

    let is_balanced = check_balance_sheet_equilibrium(
        close.total_assets,
        close.total_liabilities,
        close.total_equity,
    );

    Ok(BalanceSheetDto {
        regime_code,
        form_code: form_code.to_string(),
        as_of,
        fiscal_year_start: fy_start,
        total_assets: close.total_assets,
        total_liabilities: close.total_liabilities,
        total_equity: close.total_equity,
        is_balanced,
        lines,
    })
}

/// Returns Statement of Financial Position (`B 01-DN`) as of a cut-off date per TT99/2025.
#[get("/api/v1/reports/balance-sheet")]
pub async fn balance_sheet(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<AsOfQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let dto = compute_balance_sheet_for_date(&client.pool, &client.company_id, query.as_of).await?;
    Ok(HttpResponse::Ok().json(dto))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_non_netted_partner_separates_advances_and_preserves_gl_net() {
        // Customer A owes +250,000; Customer B prepaid -100,000 -> GL net = +150,000
        let (ar, adv) = split_non_netted_partner(
            &[Decimal::new(250_000, 0), Decimal::new(-100_000, 0)],
            Decimal::new(150_000, 0),
        );
        assert_eq!(ar, Decimal::new(250_000, 0));
        assert_eq!(adv, Decimal::new(100_000, 0));
        assert_eq!(ar - adv, Decimal::new(150_000, 0));
    }

    #[test]
    fn fiscal_year_start_computes_calendar_and_non_calendar_years() {
        assert_eq!(
            fiscal_year_start_for(NaiveDate::from_ymd_opt(2026, 3, 31).unwrap(), 1),
            NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()
        );
        assert_eq!(
            fiscal_year_start_for(NaiveDate::from_ymd_opt(2026, 2, 15).unwrap(), 4),
            NaiveDate::from_ymd_opt(2025, 4, 1).unwrap()
        );
    }
}
