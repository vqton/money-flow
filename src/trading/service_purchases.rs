//! Service Purchase Voucher (`Mua dịch vụ`): non-inventory vendor bills with
//! credit (`331` + `ar_ap_ledger`) or immediate cash/bank (`1111`/`1121`) settlement.

use crate::{
    accounting_core::{
        VoucherLineInput,
        context::ActiveClient,
        vouchers::{EInvoiceMeta, VoucherDto, post_voucher_with_einvoice_in_tx},
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::BTreeMap;

/// Payment settlement mode for a service purchase voucher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ServicePaymentMode {
    /// Unpaid / on credit (`Cr 331` + `ar_ap_ledger` `INCREASE`).
    #[default]
    Credit,
    /// Paid immediately in cash (`Cr 1111`, no `ar_ap_ledger` open item).
    Cash,
    /// Paid immediately by bank transfer (`Cr 1121`, no `ar_ap_ledger` open item).
    Bank,
}

/// A single non-inventory service expense / prepaid / project line.
#[derive(Debug, Clone, Deserialize)]
pub struct ServicePurchaseLineInput {
    /// Service line description.
    pub description: String,
    /// Target detail debit account (e.g. `6422`, `6417`, `242`, `154`).
    pub debit_account_code: String,
    /// Pre-tax service amount (`> 0`).
    pub amount: Decimal,
    /// Optional VAT rate percentage (`0`, `5`, `8`, `10`, or `None` for KCT).
    #[serde(default)]
    pub vat_rate: Option<Decimal>,
    /// Optional exact VAT amount override (`>= 0`); defaults to `(amount * vat_rate / 100).round_dp(0)`.
    #[serde(default)]
    pub vat_amount: Option<Decimal>,
    /// Optional input VAT account code (defaults to `"1331"`).
    #[serde(default)]
    pub vat_account_code: Option<String>,
}

/// Request payload for `POST /api/v1/trading/service-purchases`.
#[derive(Debug, Deserialize)]
pub struct ServicePurchaseRequest {
    /// Supplier ID (`suppliers.id`).
    pub supplier_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Settlement mode (`CREDIT`, `CASH`, `BANK`). Defaults to `CREDIT`.
    #[serde(default)]
    pub payment_mode: ServicePaymentMode,
    /// Optional cash/bank account override for `CASH` (`1111`) or `BANK` (`1121`).
    #[serde(default)]
    pub cash_account_code: Option<String>,
    /// Optional credit AP account override for `CREDIT` (defaults to `331`).
    #[serde(default)]
    pub credit_account_code: Option<String>,
    /// Optional payment due date for credit bills.
    #[serde(default)]
    pub due_date: Option<NaiveDate>,
    /// Voucher description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Service lines (`>= 1`).
    pub lines: Vec<ServicePurchaseLineInput>,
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

/// Response payload for `POST /api/v1/trading/service-purchases`.
#[derive(Debug, Serialize)]
pub struct ServicePurchaseResponse {
    /// Posted or replayed GL voucher.
    pub voucher: VoucherDto,
    /// Applied settlement mode.
    pub payment_mode: ServicePaymentMode,
    /// Sum of pre-tax service lines.
    pub subtotal: Decimal,
    /// Sum of input VAT across lines.
    pub vat_total: Decimal,
    /// Total payable / paid (`subtotal + vat_total`).
    pub grand_total: Decimal,
    /// Open AP amount added (`grand_total` for `CREDIT`, `0` for `CASH`/`BANK`).
    pub ap_open_amount: Decimal,
    /// True when replayed via idempotency key.
    pub replayed: bool,
}

/// Validated GL line breakdown and totals for a service purchase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltServiceVoucher {
    /// Balanced GL lines (`Dr Expense + Dr VAT / Cr 331 or 1111/1121`).
    pub voucher_lines: Vec<VoucherLineInput>,
    /// Pre-tax subtotal.
    pub subtotal: Decimal,
    /// Total input VAT.
    pub vat_total: Decimal,
    /// Grand total (`subtotal + vat_total`).
    pub grand_total: Decimal,
    /// Distinct non-zero VAT rates used on lines (for policy validation).
    pub vat_rates: Vec<Decimal>,
    /// Resolved credit account (`331` or cash/bank account).
    pub credit_account_code: String,
}

/// Computes exact `Decimal` VAT amount for a service line.
pub fn compute_service_line_vat(
    amount: Decimal,
    vat_rate: Option<Decimal>,
    vat_override: Option<Decimal>,
) -> Result<Decimal, ApiError> {
    if amount <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "service line amount must be > 0".to_string(),
        ));
    }
    if let Some(rate) = vat_rate
        && (rate < Decimal::ZERO || rate > Decimal::new(100, 0))
    {
        return Err(ApiError::UnprocessableEntity(
            "vat_rate must be between 0 and 100".to_string(),
        ));
    }
    if let Some(override_amt) = vat_override {
        if override_amt < Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "vat_amount must be >= 0".to_string(),
            ));
        }
        return Ok(override_amt.round_dp(4));
    }
    let rate = vat_rate.unwrap_or(Decimal::ZERO);
    if rate == Decimal::ZERO {
        return Ok(Decimal::ZERO);
    }
    Ok((amount * rate / Decimal::new(100, 0)).round_dp(0))
}

/// Validates service purchase lines and builds balanced double-entry GL lines.
pub fn build_service_purchase_voucher_lines(
    req: &ServicePurchaseRequest,
) -> Result<BuiltServiceVoucher, ApiError> {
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

    let credit_account_code = match req.payment_mode {
        ServicePaymentMode::Credit => {
            let acc = req
                .credit_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("331");
            if !acc.starts_with("331") {
                return Err(ApiError::UnprocessableEntity(
                    "credit_account_code must be a 331* payable account in CREDIT mode".to_string(),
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

    let mut debit_by_account: BTreeMap<String, Decimal> = BTreeMap::new();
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
        let debit_acc = line.debit_account_code.trim();
        if debit_acc.is_empty() {
            return Err(ApiError::UnprocessableEntity(
                "each service line debit_account_code must not be empty".to_string(),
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
        *debit_by_account
            .entry(debit_acc.to_string())
            .or_insert(Decimal::ZERO) += amount;

        if line_vat > Decimal::ZERO {
            let vat_acc = line
                .vat_account_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("1331")
                .to_string();
            *vat_by_account.entry(vat_acc).or_insert(Decimal::ZERO) += line_vat;
        }
    }

    let grand_total = subtotal + vat_total;
    let mut voucher_lines: Vec<VoucherLineInput> = debit_by_account
        .into_iter()
        .map(|(account_code, debit)| VoucherLineInput {
            account_code,
            debit,
            credit: Decimal::ZERO,
        })
        .collect();
    for (account_code, debit) in vat_by_account {
        voucher_lines.push(VoucherLineInput {
            account_code,
            debit,
            credit: Decimal::ZERO,
        });
    }
    voucher_lines.push(VoucherLineInput {
        account_code: credit_account_code.clone(),
        debit: Decimal::ZERO,
        credit: grand_total,
    });

    Ok(BuiltServiceVoucher {
        voucher_lines,
        subtotal,
        vat_total,
        grand_total,
        vat_rates,
        credit_account_code,
    })
}

/// Posts a non-inventory service purchase voucher atomically (`Dr Expense/Prepaid + 1331 / Cr 331 or 1111/1121`),
/// writing `ar_ap_ledger` (`INCREASE`) for `CREDIT` mode and `audit_logs` in the same transaction.
#[post("/api/v1/trading/service-purchases")]
pub async fn post_service_purchase(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<ServicePurchaseRequest>,
) -> Result<HttpResponse, ApiError> {
    let built = build_service_purchase_voucher_lines(&body)?;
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

    let sup_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM suppliers WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(body.supplier_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if sup_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "supplier {} not found",
            body.supplier_id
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

    let ap_open_amount = if body.payment_mode == ServicePaymentMode::Credit {
        built.grand_total
    } else {
        Decimal::ZERO
    };

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(ServicePurchaseResponse {
            voucher,
            payment_mode: body.payment_mode,
            subtotal: built.subtotal,
            vat_total: built.vat_total,
            grand_total: built.grand_total,
            ap_open_amount,
            replayed: true,
        }));
    }

    if body.payment_mode == ServicePaymentMode::Credit {
        sqlx::query(
            "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
             VALUES ($1, 'SUPPLIER', $2, $3, $4, $5, 'INCREASE')",
        )
        .bind(&client.company_id)
        .bind(body.supplier_id)
        .bind(voucher.id)
        .bind(body.posting_date)
        .bind(built.grand_total)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'SERVICE_PURCHASE', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(
        serde_json::json!({
            "supplier_id": body.supplier_id,
            "payment_mode": body.payment_mode,
            "credit_account_code": built.credit_account_code,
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

    Ok(HttpResponse::Created().json(ServicePurchaseResponse {
        voucher,
        payment_mode: body.payment_mode,
        subtotal: built.subtotal,
        vat_total: built.vat_total,
        grand_total: built.grand_total,
        ap_open_amount,
        replayed: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_request(payment_mode: ServicePaymentMode) -> ServicePurchaseRequest {
        ServicePurchaseRequest {
            supplier_id: 1,
            posting_date: NaiveDate::from_ymd_opt(2026, 12, 30).expect("valid date"),
            payment_mode,
            cash_account_code: None,
            credit_account_code: None,
            due_date: None,
            description: "Thuê văn phòng T12".to_string(),
            idempotency_key: "sp-test-1".to_string(),
            lines: vec![
                ServicePurchaseLineInput {
                    description: "Thuê VP".to_string(),
                    debit_account_code: "6422".to_string(),
                    amount: Decimal::new(10_000_000, 0),
                    vat_rate: Some(Decimal::new(10, 0)),
                    vat_amount: None,
                    vat_account_code: None,
                },
                ServicePurchaseLineInput {
                    description: "Internet".to_string(),
                    debit_account_code: "242".to_string(),
                    amount: Decimal::new(2_000_000, 0),
                    vat_rate: Some(Decimal::new(8, 0)),
                    vat_amount: None,
                    vat_account_code: None,
                },
            ],
            invoice_serial: Some("1C26TAA".to_string()),
            invoice_no: Some("0000123".to_string()),
            invoice_date: NaiveDate::from_ymd_opt(2026, 12, 30),
            partner_tax_code: Some("0101234567".to_string()),
        }
    }

    #[test]
    fn builds_credit_service_purchase_lines_with_exact_decimal_vat() {
        let req = sample_request(ServicePaymentMode::Credit);
        let built = build_service_purchase_voucher_lines(&req).expect("valid build");
        assert_eq!(built.subtotal, Decimal::new(12_000_000, 0));
        assert_eq!(built.vat_total, Decimal::new(1_160_000, 0));
        assert_eq!(built.grand_total, Decimal::new(13_160_000, 0));
        assert_eq!(built.credit_account_code, "331");
        assert!(
            built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "6422" && l.debit == Decimal::new(10_000_000, 0))
        );
        assert!(
            built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "242" && l.debit == Decimal::new(2_000_000, 0))
        );
        assert!(
            built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "1331" && l.debit == Decimal::new(1_160_000, 0))
        );
        assert!(
            built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "331" && l.credit == Decimal::new(13_160_000, 0))
        );
    }

    #[test]
    fn builds_cash_and_bank_service_purchase_lines() {
        let cash_built =
            build_service_purchase_voucher_lines(&sample_request(ServicePaymentMode::Cash))
                .expect("cash build");
        assert_eq!(cash_built.credit_account_code, "1111");
        assert!(
            cash_built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "1111" && l.credit == cash_built.grand_total)
        );

        let bank_built =
            build_service_purchase_voucher_lines(&sample_request(ServicePaymentMode::Bank))
                .expect("bank build");
        assert_eq!(bank_built.credit_account_code, "1121");
        assert!(
            bank_built
                .voucher_lines
                .iter()
                .any(|l| l.account_code == "1121" && l.credit == bank_built.grand_total)
        );
    }

    #[test]
    fn supports_kct_zero_vat_and_vat_override() {
        let mut req = sample_request(ServicePaymentMode::Credit);
        req.lines = vec![
            ServicePurchaseLineInput {
                description: "Dịch vụ KCT".to_string(),
                debit_account_code: "6427".to_string(),
                amount: Decimal::new(5_000_000, 0),
                vat_rate: None,
                vat_amount: None,
                vat_account_code: None,
            },
            ServicePurchaseLineInput {
                description: "Dịch vụ làm tròn VAT".to_string(),
                debit_account_code: "6422".to_string(),
                amount: Decimal::new(1_000_001, 0),
                vat_rate: Some(Decimal::new(10, 0)),
                vat_amount: Some(Decimal::new(100_001, 0)),
                vat_account_code: None,
            },
        ];
        let built = build_service_purchase_voucher_lines(&req).expect("kct + override");
        assert_eq!(built.subtotal, Decimal::new(6_000_001, 0));
        assert_eq!(built.vat_total, Decimal::new(100_001, 0));
        assert_eq!(built.grand_total, Decimal::new(6_100_002, 0));
    }

    #[test]
    fn rejects_invalid_amounts_empty_lines_and_invalid_vat_rate() {
        let mut empty = sample_request(ServicePaymentMode::Credit);
        empty.lines.clear();
        assert!(build_service_purchase_voucher_lines(&empty).is_err());

        let mut zero_amt = sample_request(ServicePaymentMode::Credit);
        zero_amt.lines[0].amount = Decimal::ZERO;
        assert!(build_service_purchase_voucher_lines(&zero_amt).is_err());

        let mut bad_vat = sample_request(ServicePaymentMode::Credit);
        bad_vat.lines[0].vat_rate = Some(Decimal::new(150, 0));
        assert!(build_service_purchase_voucher_lines(&bad_vat).is_err());

        let mut bad_credit_acc = sample_request(ServicePaymentMode::Credit);
        bad_credit_acc.credit_account_code = Some("1111".to_string());
        assert!(build_service_purchase_voucher_lines(&bad_credit_acc).is_err());

        let mut bad_cash_acc = sample_request(ServicePaymentMode::Cash);
        bad_cash_acc.cash_account_code = Some("331".to_string());
        assert!(build_service_purchase_voucher_lines(&bad_cash_acc).is_err());
    }
}
