//! Annual Tax Finalization HTKK XML exports: CIT (`03/TNDN`) and PIT (`05/QTT-TNCN`).

use crate::{
    accounting_core::context::ActiveClient,
    config::AppConfig,
    error::ApiError,
    firm::{auth::AuthenticatedUser, policy_params::resolve_policy_value},
    reporting::{
        compute_income_statement_for_range,
        htkk_xml::{
            HtkkTaxpayerHeader, load_taxpayer_header, record_export_audit, write_elem, write_end,
            write_envelope_header, write_start,
        },
    },
};
use actix_web::{HttpResponse, get, web};
use chrono::NaiveDate;
use quick_xml::Writer;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::io::Cursor;

/// Query parameters for annual tax finalization XML exports.
#[derive(Debug, Deserialize)]
pub struct TaxYearQuery {
    /// Tax year (`2000..=2100`).
    pub year: i32,
}

/// Summary figures for annual CIT finalization (`03/TNDN`).
#[derive(Debug, Clone, Serialize)]
pub struct Cit03TndnSummary {
    /// Taxpayer MST.
    pub company_id: String,
    /// Tax year (`2000..=2100`).
    pub tax_year: i32,
    /// Accounting profit before tax.
    pub accounting_profit_before_tax: Decimal,
    /// Taxable income (`max(0, profit_before_tax)`).
    pub taxable_income: Decimal,
    /// Statutory CIT rate (e.g. `0.20`).
    pub cit_rate: Decimal,
    /// Calculated CIT payable (`>= 0`).
    pub cit_payable: Decimal,
    /// Posted CIT expense (`8211`).
    pub posted_cit_8211: Decimal,
}

/// Summary figures for annual PIT finalization (`05/QTT-TNCN`).
#[derive(Debug, Clone, Serialize)]
pub struct Pit05QttSummary {
    /// Taxpayer MST.
    pub company_id: String,
    /// Tax year (`2000..=2100`).
    pub tax_year: i32,
    /// Distinct employees in payroll runs for the year.
    pub total_employees: i64,
    /// Total gross income (`payroll_runs.total_gross + payroll_adjustments.delta_gross`).
    pub total_gross_income: Decimal,
    /// Total employee mandatory insurance deductions.
    pub total_insurance_deduction: Decimal,
    /// Total PIT withheld (`3335`).
    pub total_pit_withheld: Decimal,
}

fn validate_tax_year(year: i32) -> Result<(NaiveDate, NaiveDate), ApiError> {
    if !(2000..=2100).contains(&year) {
        return Err(ApiError::UnprocessableEntity(
            "year must be between 2000 and 2100".to_string(),
        ));
    }
    let from = NaiveDate::from_ymd_opt(year, 1, 1)
        .ok_or_else(|| ApiError::UnprocessableEntity("invalid start year".to_string()))?;
    let to = NaiveDate::from_ymd_opt(year, 12, 31)
        .ok_or_else(|| ApiError::UnprocessableEntity("invalid end year".to_string()))?;
    Ok((from, to))
}

/// Pure builder for HTKK `03/TNDN` annual CIT finalization XML.
pub fn build_cit_03tndn_xml(
    taxpayer: &HtkkTaxpayerHeader,
    summary: &Cit03TndnSummary,
) -> Result<String, ApiError> {
    let mut w = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);
    let year_label = summary.tax_year.to_string();
    write_envelope_header(
        &mut w,
        "03/TNDN",
        "Tờ khai quyết toán thuế thu nhập doanh nghiệp (Mẫu 03/TNDN)",
        "Y",
        &year_label,
        taxpayer,
    )?;

    write_start(&mut w, "CTieuTKhaiChinh")?;
    write_elem(
        &mut w,
        "ctA1",
        &summary.accounting_profit_before_tax.round_dp(0).to_string(),
    )?;
    write_elem(
        &mut w,
        "ctC1",
        &summary.taxable_income.round_dp(0).to_string(),
    )?;
    write_elem(
        &mut w,
        "ctC6",
        &(summary.cit_rate * Decimal::new(100, 0))
            .round_dp(2)
            .normalize()
            .to_string(),
    )?;
    write_elem(&mut w, "ctC7", &summary.cit_payable.round_dp(0).to_string())?;
    write_elem(
        &mut w,
        "ctD1",
        &summary.posted_cit_8211.round_dp(0).to_string(),
    )?;
    write_end(&mut w, "CTieuTKhaiChinh")?;

    write_end(&mut w, "HSoKhaiThue")?;
    write_end(&mut w, "HSoThueDTu")?;
    String::from_utf8(w.into_inner().into_inner()).map_err(|e| ApiError::Internal(e.to_string()))
}

/// Pure builder for HTKK `05/QTT-TNCN` annual PIT finalization XML.
pub fn build_pit_05qtt_xml(
    taxpayer: &HtkkTaxpayerHeader,
    summary: &Pit05QttSummary,
) -> Result<String, ApiError> {
    let mut w = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);
    let year_label = summary.tax_year.to_string();
    write_envelope_header(
        &mut w,
        "05/QTT-TNCN",
        "Tờ khai quyết toán thuế thu nhập cá nhân (Mẫu 05/QTT-TNCN)",
        "Y",
        &year_label,
        taxpayer,
    )?;

    write_start(&mut w, "CTieuTKhaiChinh")?;
    write_elem(&mut w, "ct21", &summary.total_employees.to_string())?;
    write_elem(
        &mut w,
        "ct22",
        &summary.total_gross_income.round_dp(0).to_string(),
    )?;
    write_elem(
        &mut w,
        "ct27",
        &summary.total_insurance_deduction.round_dp(0).to_string(),
    )?;
    write_elem(
        &mut w,
        "ct29",
        &summary.total_pit_withheld.round_dp(0).to_string(),
    )?;
    write_end(&mut w, "CTieuTKhaiChinh")?;

    write_end(&mut w, "HSoKhaiThue")?;
    write_end(&mut w, "HSoThueDTu")?;
    String::from_utf8(w.into_inner().into_inner()).map_err(|e| ApiError::Internal(e.to_string()))
}

/// Exports HTKK annual CIT finalization (`03/TNDN`) UTF-8 XML.
#[get("/api/v1/reports/htkk/cit-03tndn")]
pub async fn export_htkk_cit_03tndn(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<TaxYearQuery>,
) -> Result<HttpResponse, ApiError> {
    let _ = validate_tax_year(query.year)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let taxpayer = load_taxpayer_header(&client.pool, &client.company_id).await?;
    let start_month = sqlx::query_scalar::<_, i16>(
        "SELECT fiscal_year_start_month FROM company_profile WHERE company_id = $1",
    )
    .bind(&client.company_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .unwrap_or(1)
    .clamp(1, 12) as u32;
    let from_date = NaiveDate::from_ymd_opt(query.year, start_month, 1)
        .ok_or_else(|| ApiError::UnprocessableEntity("invalid fiscal year start".to_string()))?;
    let to_date = if start_month == 1 {
        NaiveDate::from_ymd_opt(query.year, 12, 31)
    } else {
        NaiveDate::from_ymd_opt(query.year + 1, start_month, 1).and_then(|d| d.pred_opt())
    }
    .ok_or_else(|| ApiError::UnprocessableEntity("invalid fiscal year end".to_string()))?;
    let is =
        compute_income_statement_for_range(&client.pool, &client.company_id, from_date, to_date)
            .await?;

    let profit_before_tax = is.operating_profit + is.other_income - is.other_expenses;
    let taxable_income = profit_before_tax.max(Decimal::ZERO);
    let cit_rate =
        resolve_policy_value(control_pool.get_ref(), "CIT_STANDARD_RATE", to_date).await?;
    let cit_payable = (taxable_income * cit_rate).round_dp(0);

    let summary = Cit03TndnSummary {
        company_id: client.company_id.clone(),
        tax_year: query.year,
        accounting_profit_before_tax: profit_before_tax,
        taxable_income,
        cit_rate,
        cit_payable,
        posted_cit_8211: is.cit_expense,
    };

    let xml = build_cit_03tndn_xml(&taxpayer, &summary)?;
    record_export_audit(
        &client.pool,
        &client.company_id,
        user.user_id,
        "EXPORT_HTKK_03TNDN",
        &query.year.to_string(),
    )
    .await?;

    let filename = format!("03TNDN_{}_{}.xml", client.company_id, query.year);
    Ok(HttpResponse::Ok()
        .content_type("application/xml; charset=utf-8")
        .insert_header((
            "Content-Disposition",
            format!("attachment; filename=\"{filename}\""),
        ))
        .body(xml))
}

/// Exports HTKK annual PIT finalization (`05/QTT-TNCN`) UTF-8 XML.
#[get("/api/v1/reports/htkk/pit-05qtt")]
pub async fn export_htkk_pit_05qtt(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<TaxYearQuery>,
) -> Result<HttpResponse, ApiError> {
    let _ = validate_tax_year(query.year)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let taxpayer = load_taxpayer_header(&client.pool, &client.company_id).await?;
    let year_prefix = format!("{:04}-%", query.year);

    let total_employees: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT pl.employee_id)
         FROM payroll_lines pl
         JOIN payroll_runs pr ON pr.id = pl.payroll_run_id AND pr.company_id = pl.company_id
         WHERE pl.company_id = $1 AND pr.period_code LIKE $2",
    )
    .bind(&client.company_id)
    .bind(&year_prefix)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (run_gross, run_ins, run_pit): (Decimal, Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(total_gross), 0),
                COALESCE(SUM(total_employee_ins), 0),
                COALESCE(SUM(total_pit), 0)
         FROM payroll_runs
         WHERE company_id = $1 AND period_code LIKE $2",
    )
    .bind(&client.company_id)
    .bind(&year_prefix)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (adj_gross, adj_ins, adj_pit): (Decimal, Decimal, Decimal) = sqlx::query_as(
        "SELECT COALESCE(SUM(delta_gross), 0),
                COALESCE(SUM(delta_employee_ins), 0),
                COALESCE(SUM(delta_pit), 0)
         FROM payroll_adjustments
         WHERE company_id = $1 AND period_code LIKE $2",
    )
    .bind(&client.company_id)
    .bind(&year_prefix)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let summary = Pit05QttSummary {
        company_id: client.company_id.clone(),
        tax_year: query.year,
        total_employees,
        total_gross_income: run_gross + adj_gross,
        total_insurance_deduction: run_ins + adj_ins,
        total_pit_withheld: run_pit + adj_pit,
    };

    let xml = build_pit_05qtt_xml(&taxpayer, &summary)?;
    record_export_audit(
        &client.pool,
        &client.company_id,
        user.user_id,
        "EXPORT_HTKK_05QTT",
        &query.year.to_string(),
    )
    .await?;

    let filename = format!("05QTT_TNCN_{}_{}.xml", client.company_id, query.year);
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

    #[test]
    fn cit_03tndn_xml_handles_profit_and_loss_zero_clamp() {
        let taxpayer = HtkkTaxpayerHeader {
            mst: "0101234567".to_string(),
            legal_name: "Công ty Test".to_string(),
        };
        let profit = Cit03TndnSummary {
            company_id: "0101234567".to_string(),
            tax_year: 2026,
            accounting_profit_before_tax: Decimal::new(100_000_000, 0),
            taxable_income: Decimal::new(100_000_000, 0),
            cit_rate: Decimal::new(20, 2),
            cit_payable: Decimal::new(20_000_000, 0),
            posted_cit_8211: Decimal::new(20_000_000, 0),
        };
        let xml = build_cit_03tndn_xml(&taxpayer, &profit).unwrap();
        assert!(xml.contains("<maTKhai>03/TNDN</maTKhai>"));
        assert!(xml.contains("<ctC7>20000000</ctC7>"));

        let loss = Cit03TndnSummary {
            accounting_profit_before_tax: Decimal::new(-50_000_000, 0),
            taxable_income: Decimal::ZERO,
            cit_payable: Decimal::ZERO,
            posted_cit_8211: Decimal::ZERO,
            ..profit
        };
        let loss_xml = build_cit_03tndn_xml(&taxpayer, &loss).unwrap();
        assert!(loss_xml.contains("<ctA1>-50000000</ctA1>"));
        assert!(loss_xml.contains("<ctC7>0</ctC7>"));
    }

    #[test]
    fn pit_05qtt_xml_handles_active_and_zero_payroll() {
        let taxpayer = HtkkTaxpayerHeader {
            mst: "0101234567".to_string(),
            legal_name: "Công ty Test".to_string(),
        };
        let summary = Pit05QttSummary {
            company_id: "0101234567".to_string(),
            tax_year: 2026,
            total_employees: 3,
            total_gross_income: Decimal::new(900_000_000, 0),
            total_insurance_deduction: Decimal::new(80_000_000, 0),
            total_pit_withheld: Decimal::new(15_000_000, 0),
        };
        let xml = build_pit_05qtt_xml(&taxpayer, &summary).unwrap();
        assert!(xml.contains("<maTKhai>05/QTT-TNCN</maTKhai>"));
        assert!(xml.contains("<ct21>3</ct21>"));
        assert!(xml.contains("<ct29>15000000</ct29>"));

        let empty = Pit05QttSummary {
            total_employees: 0,
            total_gross_income: Decimal::ZERO,
            total_insurance_deduction: Decimal::ZERO,
            total_pit_withheld: Decimal::ZERO,
            ..summary
        };
        let empty_xml = build_pit_05qtt_xml(&taxpayer, &empty).unwrap();
        assert!(empty_xml.contains("<ct21>0</ct21>"));
    }
}
