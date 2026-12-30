//! Service Sale Voucher (`Bán dịch vụ`): non-inventory service revenue invoices with
//! credit (`131` + `ar_ap_ledger`) or immediate cash/bank (`1111`/`1121`) collection.

use crate::{
    accounting_core::{
        VoucherLineInput,
        context::ActiveClient,
        vouchers::{EInvoiceMeta, VoucherDto, post_voucher_with_einvoice_in_tx},
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
    trading::service_purchases::{ServicePaymentMode, compute_service_line_vat},
};
use actix_web::{HttpResponse, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::BTreeMap;

/// A single non-inventory service revenue line.
#[derive(Debug, Clone, Deserialize)]
pub struct ServiceSaleLineInput {
    /// Service line description.
    pub description: String,
    /// Target detail credit revenue account (e.g. `5113`, `5111`, `5118`, `711`).
    pub credit_account_code: String,
    /// Pre-tax revenue amount (`> 0`).
    pub amount: Decimal,
    /// Optional VAT rate percentage (`0`, `5`, `8`, `10`, or `None` for KCT).
    #[serde(default)]
    pub vat_rate: Option<Decimal>,
    /// Optional exact VAT amount override (`>= 0`); defaults to `(amount * vat_rate / 100).round_dp(0)`.
    #[serde(default)]
    pub vat_amount: Option<Decimal>,
    /// Optional output VAT account code (defaults to `"3331"`).
    #[serde(default)]
    pub vat_account_code: Option<String>,
}

/// Request payload for `POST /api/v1/trading/service-sales`.
#[derive(Debug, Deserialize)]
pub struct ServiceSaleRequest {
    /// Customer ID (`customers.id`).
    pub customer_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Collection mode (`CREDIT`, `CASH`, `BANK`). Defaults to `CREDIT`.
    #[serde(default)]
    pub payment_mode: ServicePaymentMode,
    /// Optional cash/bank account override for `CASH` (`111*`) or `BANK` (`112*`).
    #[serde(default)]
    pub cash_account_code: Option<String>,
    /// Optional AR account override for `CREDIT` (defaults to `131`, must start with `131`).
    #[serde(default)]
    pub debit_account_code: Option<String>,
    /// Optional collection due date for credit invoices.
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    /// Voucher description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Service lines (`>= 1`).
    pub lines: Vec<ServiceSaleLineInput>,
    /// Optional e-invoice serial (`Ký hiệu`).
    #[serde(default)]
    pub invoice_serial: Option<String>,
    /// Optional e-invoice number (`Số hóa đơn`).
    #[serde(default)]
    pub invoice_no: Option<String>,
    /// Optional e-invoice issue date.
    #[serde(default)]
    pub invoice_date: Option<NaiveDate>,
    /// Optional counterparty tax code (`MST`).
    #[serde(default)]
    pub partner_tax_code: Option<String>,
}

/// Response payload for `POST /api/v1/trading/service-sales`.
#[derive(Debug, Serialize)]
pub struct ServiceSaleResponse {
    /// Posted or replayed GL voucher.
    pub voucher: VoucherDto,
    /// Applied collection mode.
    pub payment_mode: ServicePaymentMode,
    /// Sum of pre-tax revenue lines.
    pub subtotal: Decimal,
    /// Sum of output VAT across lines.
    pub vat_total: Decimal,
    /// Total receivable / collected (`subtotal + vat_total`).
    pub grand_total: Decimal,
    /// Open AR amount added (`grand_total` for `CREDIT`, `0` for `CASH`/`BANK`).
    pub ar_open_amount: Decimal,
    /// True when replayed via idempotency key.
    pub replayed: bool,
}

/// Validated GL line breakdown and totals for a service sale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltServiceSaleVoucher {
    /// Balanced GL lines (`Dr 131 or 1111/1121 / Cr Revenue + Cr Output VAT`).
    pub voucher_lines: Vec<VoucherLineInput>,
    /// Pre-tax subtotal.
    pub subtotal: Decimal,
    /// Total output VAT.
    pub vat_total: Decimal,
    /// Grand total (`subtotal + vat_total`).
    pub grand_total: Decimal,
    /// Distinct non-zero VAT rates used on lines (for policy validation).
    pub vat_rates: Vec<Decimal>,
    /// Resolved debit account (`131*` or `111*`/`112*`).
    pub debit_account_code: String,
}

/// Validates service sale lines and builds balanced double-entry GL lines.
pub fn build_service_sale_voucher_lines(
    req: &ServiceSaleRequest,
) -> Result<BuiltServiceSaleVoucher, ApiError> {
    if req.description.trim().is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "description must not be empty".to_string(),
        ));
    }
    if req.idempotency_key.trim().is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "idempotency_key must not be empty".to_string(),
        ));
    }
    if req.lines.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "lines must not be empty".to_string(),
        ));
    }

    let debit_account_code = match req.payment_mode {
        ServicePaymentMode::Credit => {
            let acc = req
                .debit_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("131");
            if !acc.starts_with("131") {
                return Err(ApiError::UnprocessableEntity(
                    "debit_account_code must be a 131* receivable account in CREDIT mode"
                        .to_string(),
                ));
            }
            acc.to_string()
        }
        ServicePaymentMode::Cash => {
            let acc = req
                .cash_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("1111");
            if !acc.starts_with("111") {
                return Err(ApiError::UnprocessableEntity(
                    "cash_account_code must be a 111* cash account in CASH mode".to_string(),
                ));
            }
            acc.to_string()
        }
        ServicePaymentMode::Bank => {
            let acc = req
                .cash_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("1121");
            if !acc.starts_with("112") {
                return Err(ApiError::UnprocessableEntity(
                    "cash_account_code must be a 112* bank account in BANK mode".to_string(),
                ));
            }
            acc.to_string()
        }
    };

    let mut credit_by_account: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut vat_by_account: BTreeMap<String, Decimal> = BTreeMap::new();
    let mut vat_rates: Vec<Decimal> = Vec::new();
    let mut subtotal = Decimal::ZERO;
    let mut vat_total = Decimal::ZERO;

    for line in &req.lines {
        if line.description.trim().is_empty() {
            return Err(ApiError::UnprocessableEntity(
                "each service line description must not be empty".to_string(),
            ));
        }
        let credit_acc = line.credit_account_code.trim();
        if credit_acc.is_empty() {
            return Err(ApiError::UnprocessableEntity(
                "each service line credit_account_code must not be empty".to_string(),
            ));
        }
        let amount = line.amount.round_dp(4);
        let line_vat = compute_service_line_vat(amount, line.vat_rate, line.vat_amount)?;
        if let Some(rate) = line.vat_rate
            && rate > Decimal::ZERO
            && !vat_rates.contains(&rate)
        {
            vat_rates.push(rate);
        }

        subtotal += amount;
        vat_total += line_vat;
        *credit_by_account
            .entry(credit_acc.to_string())
            .or_insert(Decimal::ZERO) += amount;

        if line_vat > Decimal::ZERO {
            let vat_acc = line
                .vat_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("3331")
                .to_string();
            *vat_by_account.entry(vat_acc).or_insert(Decimal::ZERO) += line_vat;
        }
    }

    let grand_total = subtotal + vat_total;
    let mut voucher_lines = vec![VoucherLineInput {
        account_code: debit_account_code.clone(),
        debit: grand_total,
        credit: Decimal::ZERO,
    }];
    for (account_code, credit) in credit_by_account {
        voucher_lines.push(VoucherLineInput {
            account_code,
            debit: Decimal::ZERO,
            credit,
        });
    }
    for (account_code, credit) in vat_by_account {
        voucher_lines.push(VoucherLineInput {
            account_code,
            debit: Decimal::ZERO,
            credit,
        });
    }

    Ok(BuiltServiceSaleVoucher {
        voucher_lines,
        subtotal,
        vat_total,
        grand_total,
        vat_rates,
        debit_account_code,
    })
}

/// Posts a non-inventory service sale voucher atomically (`Dr 131 or 1111/1121 / Cr Revenue + 3331`),
/// writing `ar_ap_ledger` (`CUSTOMER`, `INCREASE`) for `CREDIT` mode and `audit_logs` in the same transaction.
#[post("/api/v1/trading/service-sales")]
pub async fn post_service_sale(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<ServiceSaleRequest>,
) -> Result<HttpResponse, ApiError> {
    let built = build_service_sale_voucher_lines(&body)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let existing_idem: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM vouchers WHERE company_id = $1 AND idempotency_key = $2",
    )
    .bind(&client.company_id)
    .bind(body.idempotency_key.trim())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if existing_idem.is_none() {
        for &rate in &built.vat_rates {
            crate::firm::policy_params::validate_vat_rate_for_date(
                control_pool.get_ref(),
                rate,
                body.posting_date,
            )
            .await?;
        }
    }

    let cust_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM customers WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.customer_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if cust_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "customer {} not found",
            body.customer_id
        )));
    }

    let einvoice = EInvoiceMeta {
        invoice_serial: body.invoice_serial.clone(),
        invoice_no: body.invoice_no.clone(),
        invoice_date: body.invoice_date,
        partner_tax_code: body.partner_tax_code.clone(),
    };
    let (voucher, created) = post_voucher_with_einvoice_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        &body.idempotency_key,
        &built.voucher_lines,
        Some(&einvoice),
    )
    .await?;

    let ar_open_amount = if body.payment_mode == ServicePaymentMode::Credit {
        built.grand_total
    } else {
        Decimal::ZERO
    };

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(ServiceSaleResponse {
            voucher,
            payment_mode: body.payment_mode,
            subtotal: built.subtotal,
            vat_total: built.vat_total,
            grand_total: built.grand_total,
            ar_open_amount,
            replayed: true,
        }));
    }

    if body.payment_mode == ServicePaymentMode::Credit {
        sqlx::query(
            "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
             VALUES ($1, 'CUSTOMER', $2, $3, $4, $5, 'INCREASE')",
        )
        .bind(&client.company_id)
        .bind(body.customer_id)
        .bind(voucher.id)
        .bind(body.posting_date)
        .bind(built.grand_total)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'SERVICE_SALE', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(
        serde_json::json!({
            "customer_id": body.customer_id,
            "payment_mode": body.payment_mode,
            "debit_account_code": built.debit_account_code,
            "due_date": body.due_date,
            "subtotal": built.subtotal,
            "vat_total": built.vat_total,
            "grand_total": built.grand_total,
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(ServiceSaleResponse {
        voucher,
        payment_mode: body.payment_mode,
        subtotal: built.subtotal,
        vat_total: built.vat_total,
        grand_total: built.grand_total,
        ar_open_amount,
        replayed: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_request(payment_mode: ServicePaymentMode) -> ServiceSaleRequest {
        ServiceSaleRequest {
            customer_id: 1,
            posting_date: NaiveDate::from_ymd_opt(2026, 12, 30).expect("valid date"),
            payment_mode,
            cash_account_code: None,
            debit_account_code: None,
            due_date: None,
            description: "Cung cấp dịch vụ tư vấn T12".to_string(),
            idempotency_key: "ss-test-1".to_string(),
            lines: vec![
                ServiceSaleLineInput {
                    description: "Tư vấn ERP".to_string(),
                    credit_account_code: "5113".to_string(),
                    amount: Decimal::new(20_000_000, 0),
                    vat_rate: Some(Decimal::new(10, 0)),
                    vat_amount: None,
                    vat_account_code: None,
                },
                ServiceSaleLineInput {
                    description: "Bảo trì".to_string(),
                    credit_account_code: "5111".to_string(),
                    amount: Decimal::new(5_000_000, 0),
                    vat_rate: Some(Decimal::new(8, 0)),
                    vat_amount: None,
                    vat_account_code: None,
                },
            ],
            invoice_serial: Some("1C26TAA".to_string()),
            invoice_no: Some("0000045".to_string()),
            invoice_date: NaiveDate::from_ymd_opt(2026, 12, 30),
            partner_tax_code: Some("0101234567".to_string()),
        }
    }

    #[test]
    fn builds_credit_service_sale_lines_with_exact_decimal_vat() {
        let req = sample_request(ServicePaymentMode::Credit);
        let built = build_service_sale_voucher_lines(&req).expect("valid build");
        assert_eq!(built.subtotal, Decimal::new(25_000_000, 0));
        assert_eq!(built.vat_total, Decimal::new(2_400_000, 0));
        assert_eq!(built.grand_total, Decimal::new(27_400_000, 0));
        assert_eq!(built.debit_account_code, "131");
        assert!(
            built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "131" && l.debit == Decimal::new(27_400_000, 0))
        );
        assert!(
            built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "5113" && l.credit == Decimal::new(20_000_000, 0))
        );
        assert!(
            built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "5111" && l.credit == Decimal::new(5_000_000, 0))
        );
        assert!(
            built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "3331" && l.credit == Decimal::new(2_400_000, 0))
        );
    }

    #[test]
    fn builds_cash_and_bank_service_sale_lines() {
        let cash_built =
            build_service_sale_voucher_lines(&sample_request(ServicePaymentMode::Cash))
                .expect("cash build");
        assert_eq!(cash_built.debit_account_code, "1111");
        assert!(
            cash_built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "1111" && l.debit == cash_built.grand_total)
        );

        let bank_built =
            build_service_sale_voucher_lines(&sample_request(ServicePaymentMode::Bank))
                .expect("bank build");
        assert_eq!(bank_built.debit_account_code, "1121");
        assert!(
            bank_built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "1121" && l.debit == bank_built.grand_total)
        );
    }

    #[test]
    fn rejects_invalid_prefixes_empty_lines_and_bad_amounts() {
        let mut empty = sample_request(ServicePaymentMode::Credit);
        empty.lines.clear();
        assert!(build_service_sale_voucher_lines(&empty).is_err());

        let mut bad_debit_acc = sample_request(ServicePaymentMode::Credit);
        bad_debit_acc.debit_account_code = Some("1111".to_string());
        assert!(build_service_sale_voucher_lines(&bad_debit_acc).is_err());

        let mut bad_cash_acc = sample_request(ServicePaymentMode::Cash);
        bad_cash_acc.cash_account_code = Some("131".to_string());
        assert!(build_service_sale_voucher_lines(&bad_cash_acc).is_err());

        let mut bad_bank_acc = sample_request(ServicePaymentMode::Bank);
        bad_bank_acc.cash_account_code = Some("1111".to_string());
        assert!(build_service_sale_voucher_lines(&bad_bank_acc).is_err());
    }
}
