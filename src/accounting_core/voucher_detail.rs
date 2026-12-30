//! Voucher detail retrieval endpoint (`GET /api/v1/accounting/vouchers/{id}`).

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::PgPool;

/// Single line inside a voucher detail response.
#[derive(Debug, Serialize)]
pub struct VoucherDetailLineDto {
    /// 1-based line number.
    pub line_no: i32,
    /// Account code in `chart_of_accounts`.
    pub account_code: String,
    /// Vietnamese account name (`chart_of_accounts.name_vi`).
    pub account_name: String,
    /// Debit amount in VND (`>= 0`).
    pub debit: Decimal,
    /// Credit amount in VND (`>= 0`).
    pub credit: Decimal,
}

/// Full voucher detail DTO (`header` + `VAT metadata` + `lines`).
#[derive(Debug, Serialize)]
pub struct VoucherDetailDto {
    /// Internal voucher ID.
    pub id: i64,
    /// Gapless voucher number.
    pub voucher_number: String,
    /// Posting date.
    pub posting_date: NaiveDate,
    /// Accounting period code.
    pub period_code: String,
    /// Description.
    pub description: String,
    /// `POSTED`, `REVERSED`, or `VOIDED`.
    pub status: String,
    /// Optional correction type (`FULL_REVERSAL` | `ADJUSTMENT`).
    pub correction_type: Option<String>,
    /// Optional linked original voucher ID.
    pub reversal_of_voucher_id: Option<i64>,
    /// Optional e-invoice serial.
    pub invoice_serial: Option<String>,
    /// Optional e-invoice number.
    pub invoice_no: Option<String>,
    /// Optional e-invoice date.
    pub invoice_date: Option<NaiveDate>,
    /// Optional counterparty tax code.
    pub partner_tax_code: Option<String>,
    /// Total voucher debit/credit amount.
    pub total_amount: Decimal,
    /// Ordered journal lines.
    pub lines: Vec<VoucherDetailLineDto>,
}

type VoucherHeaderRow = (
    i64,
    String,
    NaiveDate,
    String,
    String,
    String,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<NaiveDate>,
    Option<String>,
);

/// Returns full voucher header, VAT metadata, and ordered `voucher_lines` for the active client.
#[get("/api/v1/accounting/vouchers/{id}")]
pub async fn get_voucher_detail(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
) -> Result<HttpResponse, ApiError> {
    let voucher_id = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let header = sqlx::query_as::<_, VoucherHeaderRow>(
        "SELECT id, voucher_number, posting_date, period_code, description, status,
                correction_type, reversal_of_voucher_id,
                invoice_serial, invoice_no, invoice_date, partner_tax_code
         FROM vouchers
         WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(voucher_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let Some((
        id,
        voucher_number,
        posting_date,
        period_code,
        description,
        status,
        correction_type,
        reversal_of_voucher_id,
        invoice_serial,
        invoice_no,
        invoice_date,
        partner_tax_code,
    )) = header
    else {
        return Err(ApiError::NotFound(format!(
            "voucher `{voucher_id}` not found"
        )));
    };

    let line_rows = sqlx::query_as::<_, (i32, String, String, Decimal, Decimal)>(
        "SELECT l.line_no, l.account_code, COALESCE(c.name_vi, ''), l.debit, l.credit
         FROM voucher_lines l
         LEFT JOIN chart_of_accounts c
           ON c.company_id = l.company_id AND c.account_code = l.account_code
         WHERE l.company_id = $1 AND l.voucher_id = $2
         ORDER BY l.line_no ASC",
    )
    .bind(&client.company_id)
    .bind(id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut total_amount = Decimal::ZERO;
    let lines: Vec<VoucherDetailLineDto> = line_rows
        .into_iter()
        .map(|(line_no, account_code, account_name, debit, credit)| {
            total_amount += debit;
            VoucherDetailLineDto {
                line_no,
                account_code,
                account_name,
                debit,
                credit,
            }
        })
        .collect();

    Ok(HttpResponse::Ok().json(VoucherDetailDto {
        id,
        voucher_number,
        posting_date,
        period_code,
        description,
        status,
        correction_type,
        reversal_of_voucher_id,
        invoice_serial,
        invoice_no,
        invoice_date,
        partner_tax_code,
        total_amount,
        lines,
    }))
}
