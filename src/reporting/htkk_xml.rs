//! HTKK 5.x Statutory XML Exports (`01/GTGT` & `BCTC` `B 01-DN`/`B 02-DN`/`B 03-DN`).

use crate::{
    accounting_core::context::ActiveClient,
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
    reporting::{
        IncomeStatementDto,
        b01_dn::{BalanceSheetDto, compute_balance_sheet_for_date},
        cash_flow::{CashFlowStatementDto, compute_cash_flow_for_range},
        compute_income_statement_for_range, compute_vat_net,
        tax_ledger::VatLedgerRowDto,
    },
};
use actix_web::{HttpResponse, get, web};
use chrono::NaiveDate;
use quick_xml::{
    Writer,
    events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event},
};
use rust_decimal::Decimal;
use serde::Deserialize;
use sqlx::PgPool;
use std::io::Cursor;

/// Parsed HTKK filing period (`YYYY-MM` or `YYYY-QN`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtkkPeriod {
    /// Original code (e.g., `2026-12` or `2026-Q4`).
    pub code: String,
    /// Inclusive start date.
    pub start_date: NaiveDate,
    /// Inclusive end date.
    pub end_date: NaiveDate,
    /// HTKK period type (`M` or `Q`).
    pub period_type: &'static str,
    /// HTKK display label (e.g., `12/2026` or `Q4/2026`).
    pub htkk_label: String,
}

/// Parses `YYYY-MM` or `YYYY-QN` (`N` in `1..=4`) into exact inclusive date bounds.
pub fn parse_htkk_period(raw: &str) -> Result<HtkkPeriod, ApiError> {
    let code = raw.trim().to_uppercase();
    if let Some((y_str, q_str)) = code.split_once("-Q") {
        let year: i32 = y_str
            .parse()
            .map_err(|_| ApiError::UnprocessableEntity("invalid period_code year".to_string()))?;
        let quarter: u32 = q_str
            .parse()
            .map_err(|_| ApiError::UnprocessableEntity("invalid quarter".to_string()))?;
        if !(1..=4).contains(&quarter) {
            return Err(ApiError::UnprocessableEntity(
                "quarter must be 1..=4".to_string(),
            ));
        }
        let start_month = (quarter - 1) * 3 + 1;
        let end_month = start_month + 2;
        let start_date = NaiveDate::from_ymd_opt(year, start_month, 1)
            .ok_or_else(|| ApiError::UnprocessableEntity("invalid start date".to_string()))?;
        let end_date = month_last_day(year, end_month)?;
        return Ok(HtkkPeriod {
            code: format!("{year:04}-Q{quarter}"),
            start_date,
            end_date,
            period_type: "Q",
            htkk_label: format!("Q{quarter}/{year:04}"),
        });
    }

    let parts: Vec<&str> = code.split('-').collect();
    if parts.len() == 2 {
        let year: i32 = parts[0]
            .parse()
            .map_err(|_| ApiError::UnprocessableEntity("invalid period_code year".to_string()))?;
        let month: u32 = parts[1]
            .parse()
            .map_err(|_| ApiError::UnprocessableEntity("invalid period_code month".to_string()))?;
        if !(1..=12).contains(&month) {
            return Err(ApiError::UnprocessableEntity(
                "month must be 01..=12".to_string(),
            ));
        }
        let start_date = NaiveDate::from_ymd_opt(year, month, 1)
            .ok_or_else(|| ApiError::UnprocessableEntity("invalid start date".to_string()))?;
        let end_date = month_last_day(year, month)?;
        return Ok(HtkkPeriod {
            code: format!("{year:04}-{month:02}"),
            start_date,
            end_date,
            period_type: "M",
            htkk_label: format!("{month:02}/{year:04}"),
        });
    }

    Err(ApiError::UnprocessableEntity(
        "period_code must be YYYY-MM or YYYY-QN".to_string(),
    ))
}

fn month_last_day(year: i32, month: u32) -> Result<NaiveDate, ApiError> {
    let (next_y, next_m) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first_next = NaiveDate::from_ymd_opt(next_y, next_m, 1)
        .ok_or_else(|| ApiError::UnprocessableEntity("invalid date".to_string()))?;
    first_next
        .pred_opt()
        .ok_or_else(|| ApiError::UnprocessableEntity("invalid date".to_string()))
}

/// Taxpayer header for HTKK XML envelope.
#[derive(Debug, Clone)]
pub struct HtkkTaxpayerHeader {
    /// Tax code (`MST`).
    pub mst: String,
    /// Legal name.
    pub legal_name: String,
}

pub(crate) fn write_elem(
    w: &mut Writer<Cursor<Vec<u8>>>,
    tag: &str,
    text: &str,
) -> Result<(), ApiError> {
    w.write_event(Event::Start(BytesStart::new(tag)))
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    w.write_event(Event::Text(BytesText::new(text)))
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    w.write_event(Event::End(BytesEnd::new(tag)))
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub(crate) fn write_start(w: &mut Writer<Cursor<Vec<u8>>>, tag: &str) -> Result<(), ApiError> {
    w.write_event(Event::Start(BytesStart::new(tag)))
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub(crate) fn write_end(w: &mut Writer<Cursor<Vec<u8>>>, tag: &str) -> Result<(), ApiError> {
    w.write_event(Event::End(BytesEnd::new(tag)))
        .map_err(|e| ApiError::Internal(e.to_string()))
}

pub(crate) fn write_envelope_header(
    w: &mut Writer<Cursor<Vec<u8>>>,
    form_code: &str,
    form_name: &str,
    period_type: &str,
    period_label: &str,
    taxpayer: &HtkkTaxpayerHeader,
) -> Result<(), ApiError> {
    w.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    write_start(w, "HSoThueDTu")?;
    write_start(w, "HSoKhaiThue")?;
    write_start(w, "TTinChung")?;
    write_start(w, "TTinTKhai")?;
    write_elem(w, "maTKhai", form_code)?;
    write_elem(w, "tenTKhai", form_name)?;
    write_start(w, "KyKKhaiThue")?;
    write_elem(w, "kieuKy", period_type)?;
    write_elem(w, "kyKKhai", period_label)?;
    write_end(w, "KyKKhaiThue")?;
    write_end(w, "TTinTKhai")?;
    write_start(w, "NNT")?;
    write_elem(w, "mst", &taxpayer.mst)?;
    write_elem(w, "tenNNT", &taxpayer.legal_name)?;
    write_end(w, "NNT")?;
    write_end(w, "TTinChung")
}

/// Builds an HTKK 5.x UTF-8 XML document for `Tờ khai 01/GTGT` and `Bảng kê 01-1/01-2`.
pub fn build_vat_01gtgt_xml(
    taxpayer: &HtkkTaxpayerHeader,
    period: &HtkkPeriod,
    input_vat: Decimal,
    output_vat: Decimal,
    rows: &[VatLedgerRowDto],
) -> Result<String, ApiError> {
    let mut w = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);
    write_envelope_header(
        &mut w,
        "01/GTGT",
        "Tờ khai thuế giá trị gia tăng (TT80/2021)",
        period.period_type,
        &period.htkk_label,
        taxpayer,
    )?;

    let net = compute_vat_net(output_vat, input_vat);
    let payable = if net > Decimal::ZERO {
        net
    } else {
        Decimal::ZERO
    };
    let carried = if net < Decimal::ZERO {
        -net
    } else {
        Decimal::ZERO
    };

    write_start(&mut w, "CTieuTKhaiChinh")?;
    write_elem(&mut w, "ct21", if rows.is_empty() { "1" } else { "0" })?;
    write_elem(&mut w, "ct23", &input_vat.round_dp(0).to_string())?;
    write_elem(&mut w, "ct25", &input_vat.round_dp(0).to_string())?;
    write_elem(&mut w, "ct35", &output_vat.round_dp(0).to_string())?;
    write_elem(&mut w, "ct36", &output_vat.round_dp(0).to_string())?;
    write_elem(&mut w, "ct40", &payable.round_dp(0).to_string())?;
    write_elem(&mut w, "ct43", &carried.round_dp(0).to_string())?;
    write_end(&mut w, "CTieuTKhaiChinh")?;

    write_start(&mut w, "PLuc")?;
    write_start(&mut w, "PL_01_1_GTGT")?;
    for r in rows.iter().filter(|x| x.direction == "OUTPUT") {
        write_start(&mut w, "ChiTiet")?;
        write_elem(&mut w, "soCT", &r.voucher_number)?;
        write_elem(
            &mut w,
            "kyHieuHD",
            r.invoice_serial.as_deref().unwrap_or(""),
        )?;
        write_elem(&mut w, "soHD", r.invoice_no.as_deref().unwrap_or(""))?;
        write_elem(
            &mut w,
            "ngayHD",
            &r.invoice_date
                .map(|d| d.to_string())
                .unwrap_or_else(|| r.posting_date.to_string()),
        )?;
        write_elem(
            &mut w,
            "mstMua",
            r.partner_tax_code.as_deref().unwrap_or(""),
        )?;
        write_elem(&mut w, "thueGTGT", &r.vat_amount.round_dp(0).to_string())?;
        write_end(&mut w, "ChiTiet")?;
    }
    write_end(&mut w, "PL_01_1_GTGT")?;

    write_start(&mut w, "PL_01_2_GTGT")?;
    for r in rows.iter().filter(|x| x.direction == "INPUT") {
        write_start(&mut w, "ChiTiet")?;
        write_elem(&mut w, "soCT", &r.voucher_number)?;
        write_elem(
            &mut w,
            "kyHieuHD",
            r.invoice_serial.as_deref().unwrap_or(""),
        )?;
        write_elem(&mut w, "soHD", r.invoice_no.as_deref().unwrap_or(""))?;
        write_elem(
            &mut w,
            "ngayHD",
            &r.invoice_date
                .map(|d| d.to_string())
                .unwrap_or_else(|| r.posting_date.to_string()),
        )?;
        write_elem(
            &mut w,
            "mstBan",
            r.partner_tax_code.as_deref().unwrap_or(""),
        )?;
        write_elem(&mut w, "thueGTGT", &r.vat_amount.round_dp(0).to_string())?;
        write_end(&mut w, "ChiTiet")?;
    }
    write_end(&mut w, "PL_01_2_GTGT")?;
    write_end(&mut w, "PLuc")?;

    write_end(&mut w, "HSoKhaiThue")?;
    write_end(&mut w, "HSoThueDTu")?;

    String::from_utf8(w.into_inner().into_inner()).map_err(|e| ApiError::Internal(e.to_string()))
}

/// Builds an HTKK UTF-8 XML document for annual `BCTC` parameterized by regime (`TT99_2025` vs `TT133_2016`).
pub fn build_bctc_xml_for_regime(
    regime_code: &str,
    taxpayer: &HtkkTaxpayerHeader,
    bs: &BalanceSheetDto,
    is: &IncomeStatementDto,
    cf: &CashFlowStatementDto,
) -> Result<String, ApiError> {
    if !bs.is_balanced {
        return Err(ApiError::UnprocessableEntity(
            "cannot export HTKK BCTC XML: Balance Sheet is unbalanced (total_assets != total_liabilities + total_equity)".to_string(),
        ));
    }

    let is_tt133 = regime_code == "TT133_2016";
    let (ma_tkhai, ten_tkhai, b01_tag, b02_tag, b03_tag) = if is_tt133 {
        (
            "BCTC_TT133",
            "Bộ Báo cáo Tài chính Doanh nghiệp nhỏ và vừa (TT 133/2016/TT-BTC)",
            "B01a_DNN",
            "B02_DNN",
            "B03_DNN",
        )
    } else {
        (
            "BCTC_TT99",
            "Bộ Báo cáo Tài chính (TT 99/2025/TT-BTC)",
            "B01_DN",
            "B02_DN",
            "B03_DN",
        )
    };

    let mut w = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);
    let year_label = bs.as_of.format("%Y").to_string();
    write_envelope_header(&mut w, ma_tkhai, ten_tkhai, "Y", &year_label, taxpayer)?;

    write_start(&mut w, "CTieuTKhaiChinh")?;
    write_start(&mut w, b01_tag)?;
    for line in &bs.lines {
        write_elem(
            &mut w,
            &format!("ct{}", line.code),
            &line.closing_amount.round_dp(0).to_string(),
        )?;
    }
    write_end(&mut w, b01_tag)?;

    write_start(&mut w, b02_tag)?;
    if is_tt133 {
        write_elem(&mut w, "ct01", &is.revenue.round_dp(0).to_string())?;
        write_elem(&mut w, "ct11", &is.cogs.round_dp(0).to_string())?;
        write_elem(&mut w, "ct20", &is.gross_profit.round_dp(0).to_string())?;
        write_elem(&mut w, "ct21", &is.financial_income.round_dp(0).to_string())?;
        write_elem(
            &mut w,
            "ct22",
            &is.financial_expenses.round_dp(0).to_string(),
        )?;
        write_elem(
            &mut w,
            "ct24",
            &is.operating_expenses.round_dp(0).to_string(),
        )?;
        write_elem(&mut w, "ct30", &is.operating_profit.round_dp(0).to_string())?;
        write_elem(&mut w, "ct31", &is.other_income.round_dp(0).to_string())?;
        write_elem(&mut w, "ct32", &is.other_expenses.round_dp(0).to_string())?;
        write_elem(&mut w, "ct51", &is.cit_expense.round_dp(0).to_string())?;
        write_elem(&mut w, "ct60", &is.net_profit.round_dp(0).to_string())?;
    } else {
        write_elem(&mut w, "ct01", &is.gross_revenue.round_dp(0).to_string())?;
        write_elem(
            &mut w,
            "ct02",
            &is.revenue_deductions.round_dp(0).to_string(),
        )?;
        write_elem(&mut w, "ct10", &is.revenue.round_dp(0).to_string())?;
        write_elem(&mut w, "ct11", &is.cogs.round_dp(0).to_string())?;
        write_elem(&mut w, "ct20", &is.gross_profit.round_dp(0).to_string())?;
        write_elem(&mut w, "ct22", &is.financial_income.round_dp(0).to_string())?;
        write_elem(
            &mut w,
            "ct23",
            &is.financial_expenses.round_dp(0).to_string(),
        )?;
        write_elem(&mut w, "ct25", &is.selling_expenses.round_dp(0).to_string())?;
        write_elem(&mut w, "ct26", &is.admin_expenses.round_dp(0).to_string())?;
        write_elem(&mut w, "ct30", &is.operating_profit.round_dp(0).to_string())?;
        write_elem(&mut w, "ct31", &is.other_income.round_dp(0).to_string())?;
        write_elem(&mut w, "ct32", &is.other_expenses.round_dp(0).to_string())?;
        write_elem(&mut w, "ct51", &is.cit_expense.round_dp(0).to_string())?;
        write_elem(&mut w, "ct60", &is.net_profit.round_dp(0).to_string())?;
    }
    write_end(&mut w, b02_tag)?;

    write_start(&mut w, b03_tag)?;
    for line in &cf.lines {
        write_elem(
            &mut w,
            &format!("ct{}", line.code),
            &line.amount.round_dp(0).to_string(),
        )?;
    }
    write_end(&mut w, b03_tag)?;
    write_end(&mut w, "CTieuTKhaiChinh")?;

    write_end(&mut w, "HSoKhaiThue")?;
    write_end(&mut w, "HSoThueDTu")?;

    String::from_utf8(w.into_inner().into_inner()).map_err(|e| ApiError::Internal(e.to_string()))
}

/// Builds an HTKK UTF-8 XML document for annual `BCTC` using `bs.regime_code`.
pub fn build_bctc_xml(
    taxpayer: &HtkkTaxpayerHeader,
    bs: &BalanceSheetDto,
    is: &IncomeStatementDto,
    cf: &CashFlowStatementDto,
) -> Result<String, ApiError> {
    build_bctc_xml_for_regime(&bs.regime_code, taxpayer, bs, is, cf)
}

/// Query for `GET /api/v1/tax/htkk/vat-01gtgt`.
#[derive(Debug, Deserialize)]
pub struct HtkkVatQuery {
    /// Month (`YYYY-MM`) or Quarter (`YYYY-QN`).
    pub period_code: String,
}

/// Query for `GET /api/v1/reports/htkk/bctc`.
#[derive(Debug, Deserialize)]
pub struct HtkkBctcQuery {
    /// Cut-off date (`YYYY-MM-DD`).
    pub as_of: NaiveDate,
    /// Period code for P&L (`YYYY-MM`).
    pub period_code: String,
}

pub(crate) async fn load_taxpayer_header(
    pool: &PgPool,
    company_id: &str,
) -> Result<HtkkTaxpayerHeader, ApiError> {
    let legal_name: String =
        sqlx::query_scalar("SELECT legal_name FROM company_profile WHERE company_id = $1")
            .bind(company_id)
            .fetch_optional(pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
            .map(|s: String| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                ApiError::UnprocessableEntity(
                    "missing company_profile or legal_name for HTKK XML export".to_string(),
                )
            })?;

    Ok(HtkkTaxpayerHeader {
        mst: company_id.to_string(),
        legal_name,
    })
}

pub(crate) async fn record_export_audit(
    pool: &PgPool,
    company_id: &str,
    user_id: i64,
    action: &str,
    entity_id: &str,
) -> Result<(), ApiError> {
    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
         VALUES ($1, $2, $3, 'HTKK_XML', $4)",
    )
    .bind(company_id)
    .bind(user_id)
    .bind(action)
    .bind(entity_id)
    .execute(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(())
}

/// Exports HTKK `01/GTGT` + `Bảng kê 01-1/01-2` UTF-8 XML for a month or quarter.
#[get("/api/v1/tax/htkk/vat-01gtgt")]
pub async fn export_htkk_vat_01gtgt(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<HtkkVatQuery>,
) -> Result<HttpResponse, ApiError> {
    let period = parse_htkk_period(&query.period_code)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let taxpayer = load_taxpayer_header(&client.pool, &client.company_id).await?;

    let (output_vat, input_vat): (Decimal, Decimal) = sqlx::query_as(
        "SELECT
            COALESCE(SUM(CASE WHEN l.account_code LIKE '3331%' THEN l.credit - l.debit ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN l.account_code LIKE '133%' THEN l.debit - l.credit ELSE 0 END), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1
           AND v.status IN ('POSTED', 'REVERSED')
           AND v.posting_date BETWEEN $2 AND $3",
    )
    .bind(&client.company_id)
    .bind(period.start_date)
    .bind(period.end_date)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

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
           AND v.posting_date BETWEEN $2 AND $3
           AND v.status IN ('POSTED', 'REVERSED')
           AND (l.account_code LIKE '133%' OR l.account_code LIKE '3331%')
         GROUP BY v.id, v.voucher_number, v.posting_date, direction,
                  v.invoice_serial, v.invoice_no, v.invoice_date, v.partner_tax_code, v.description
         HAVING SUM(CASE WHEN l.account_code LIKE '3331%' THEN l.credit - l.debit ELSE l.debit - l.credit END) <> 0
         ORDER BY v.posting_date ASC, v.id ASC",
    )
    .bind(&client.company_id)
    .bind(period.start_date)
    .bind(period.end_date)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let xml = build_vat_01gtgt_xml(&taxpayer, &period, input_vat, output_vat, &rows)?;
    record_export_audit(
        &client.pool,
        &client.company_id,
        user.user_id,
        "EXPORT_HTKK_VAT",
        &period.code,
    )
    .await?;

    let filename = format!("01_GTGT_{}_{}.xml", client.company_id, period.code);
    Ok(HttpResponse::Ok()
        .content_type("application/xml; charset=utf-8")
        .insert_header((
            "Content-Disposition",
            format!("attachment; filename=\"{filename}\""),
        ))
        .body(xml))
}

/// Exports HTKK annual `BCTC` (`B 01-DN`, `B 02-DN`, `B 03-DN`) UTF-8 XML.
#[get("/api/v1/reports/htkk/bctc")]
pub async fn export_htkk_bctc(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<HtkkBctcQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let taxpayer = load_taxpayer_header(&client.pool, &client.company_id).await?;
    let bs = compute_balance_sheet_for_date(&client.pool, &client.company_id, query.as_of).await?;
    let is = compute_income_statement_for_range(
        &client.pool,
        &client.company_id,
        bs.fiscal_year_start,
        query.as_of,
    )
    .await?;
    let cf = compute_cash_flow_for_range(
        &client.pool,
        &client.company_id,
        bs.fiscal_year_start,
        query.as_of,
    )
    .await?;

    let xml = build_bctc_xml(&taxpayer, &bs, &is, &cf)?;
    record_export_audit(
        &client.pool,
        &client.company_id,
        user.user_id,
        "EXPORT_HTKK_BCTC",
        &query.as_of.to_string(),
    )
    .await?;

    let filename = format!("BCTC_{}_{}.xml", client.company_id, query.as_of);
    Ok(HttpResponse::Ok()
        .content_type("application/xml; charset=utf-8")
        .insert_header((
            "Content-Disposition",
            format!("attachment; filename=\"{filename}\""),
        ))
        .body(xml))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reporting::b01_dn::BalanceSheetLineDto;

    #[test]
    fn parses_monthly_and_quarterly_htkk_periods() {
        let m = parse_htkk_period("2026-02").expect("valid month");
        assert_eq!(
            m.start_date,
            NaiveDate::from_ymd_opt(2026, 2, 1).expect("d")
        );
        assert_eq!(m.end_date, NaiveDate::from_ymd_opt(2026, 2, 28).expect("d"));
        assert_eq!(m.period_type, "M");
        assert_eq!(m.htkk_label, "02/2026");

        let q = parse_htkk_period("2026-Q4").expect("valid quarter");
        assert_eq!(
            q.start_date,
            NaiveDate::from_ymd_opt(2026, 10, 1).expect("d")
        );
        assert_eq!(
            q.end_date,
            NaiveDate::from_ymd_opt(2026, 12, 31).expect("d")
        );
        assert_eq!(q.period_type, "Q");
        assert_eq!(q.htkk_label, "Q4/2026");

        assert!(parse_htkk_period("2026-Q5").is_err());
        assert!(parse_htkk_period("2026-13").is_err());
    }

    #[test]
    fn builds_01gtgt_xml_with_zero_filing_and_escaped_text() {
        let taxpayer = HtkkTaxpayerHeader {
            mst: "0101234567".to_string(),
            legal_name: "Công ty A & B".to_string(),
        };
        let period = parse_htkk_period("2026-12").expect("p");
        let xml = build_vat_01gtgt_xml(&taxpayer, &period, Decimal::ZERO, Decimal::ZERO, &[])
            .expect("xml");
        assert!(xml.contains("<maTKhai>01/GTGT</maTKhai>"));
        assert!(xml.contains("<mst>0101234567</mst>"));
        assert!(xml.contains("Công ty A &amp; B"));
        assert!(xml.contains("<ct21>1</ct21>"));
    }

    #[test]
    fn builds_bctc_xml_and_rejects_unbalanced_b01() {
        let taxpayer = HtkkTaxpayerHeader {
            mst: "0101234567".to_string(),
            legal_name: "Công ty Test".to_string(),
        };
        let as_of = NaiveDate::from_ymd_opt(2026, 12, 31).expect("d");
        let unbalanced_bs = BalanceSheetDto {
            regime_code: "TT99_2025".to_string(),
            form_code: "B 01-DN".to_string(),
            as_of,
            fiscal_year_start: NaiveDate::from_ymd_opt(2026, 1, 1).expect("d"),
            total_assets: Decimal::new(100, 0),
            total_liabilities: Decimal::new(50, 0),
            total_equity: Decimal::new(40, 0),
            is_balanced: false,
            lines: vec![],
        };
        let is = IncomeStatementDto {
            regime_code: "TT99_2025".to_string(),
            form_code: "B 02-DN".to_string(),
            period_code: "2026-12".to_string(),
            gross_revenue: Decimal::new(500, 0),
            revenue_deductions: Decimal::ZERO,
            revenue: Decimal::new(500, 0),
            cogs: Decimal::new(300, 0),
            gross_profit: Decimal::new(200, 0),
            financial_income: Decimal::ZERO,
            financial_expenses: Decimal::ZERO,
            selling_expenses: Decimal::ZERO,
            admin_expenses: Decimal::new(100, 0),
            operating_expenses: Decimal::new(100, 0),
            operating_profit: Decimal::new(100, 0),
            other_income: Decimal::ZERO,
            other_expenses: Decimal::ZERO,
            cit_expense: Decimal::ZERO,
            net_profit: Decimal::new(100, 0),
            prior_period: None,
        };
        let cf = CashFlowStatementDto {
            from_date: NaiveDate::from_ymd_opt(2026, 1, 1).expect("d"),
            to_date: as_of,
            operating_cash_flow: Decimal::ZERO,
            investing_cash_flow: Decimal::ZERO,
            financing_cash_flow: Decimal::ZERO,
            net_cash_flow: Decimal::ZERO,
            opening_cash: Decimal::ZERO,
            closing_cash: Decimal::ZERO,
            is_reconciled: true,
            lines: vec![],
        };

        assert!(build_bctc_xml(&taxpayer, &unbalanced_bs, &is, &cf).is_err());

        let balanced_bs = BalanceSheetDto {
            is_balanced: true,
            total_equity: Decimal::new(50, 0),
            lines: vec![BalanceSheetLineDto {
                code: "270".to_string(),
                name_vi: "TỔNG CỘNG TÀI SẢN".to_string(),
                opening_amount: Decimal::ZERO,
                closing_amount: Decimal::new(100, 0),
            }],
            ..unbalanced_bs
        };
        let xml = build_bctc_xml(&taxpayer, &balanced_bs, &is, &cf).expect("bctc xml");
        assert!(xml.contains("<maTKhai>BCTC_TT99</maTKhai>"));
        assert!(xml.contains("<B01_DN>"));
        assert!(xml.contains("<ct270>100</ct270>"));
        assert!(xml.contains("<ct60>100</ct60>"));

        let tt133_xml = build_bctc_xml_for_regime("TT133_2016", &taxpayer, &balanced_bs, &is, &cf)
            .expect("tt133 bctc xml");
        assert!(tt133_xml.contains("<maTKhai>BCTC_TT133</maTKhai>"));
        assert!(tt133_xml.contains("<B01a_DNN>"));
        assert!(tt133_xml.contains("<B02_DNN>"));
        assert!(tt133_xml.contains("<B03_DNN>"));
    }
}
