//! Treasury & Subledgers: Customers, Suppliers, Bank Accounts, and AR/AP reconciliation.

pub mod allocation;
pub mod master_data;
pub use allocation::*;
pub use master_data::*;

use crate::{
    accounting_core::{VoucherLineInput, context::ActiveClient, vouchers::post_voucher_in_tx},
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Partner DTO (Customer or Supplier — kept strictly separate per statutory rules).
#[derive(Debug, Serialize)]
pub struct PartnerDto {
    /// Internal partner ID.
    pub id: i64,
    /// Partner code.
    pub code: String,
    /// Legal/display name.
    pub name: String,
    /// Optional Tax Code (MST).
    pub tax_code: Option<String>,
}

/// Request payload to create a customer or supplier.
#[derive(Debug, Deserialize)]
pub struct CreatePartnerRequest {
    /// Unique partner code within the client.
    pub code: String,
    /// Partner name.
    pub name: String,
    /// Optional Tax Code (MST).
    pub tax_code: Option<String>,
}

/// Bank account DTO.
#[derive(Debug, Serialize)]
pub struct BankAccountDto {
    /// Internal bank account ID.
    pub id: i64,
    /// Bank account number.
    pub account_number: String,
    /// Bank name.
    pub bank_name: String,
    /// Linked GL account code (e.g. `1121`).
    pub gl_account_code: String,
}

/// Request payload to register a bank account.
#[derive(Debug, Deserialize)]
pub struct CreateBankAccountRequest {
    /// Bank account number.
    pub account_number: String,
    /// Bank name.
    pub bank_name: String,
    /// Linked GL account code (defaults to `1121`).
    pub gl_account_code: Option<String>,
}

/// Validates that a partner code is non-empty and <= 32 chars.
pub fn validate_partner_code(raw: &str) -> Result<&str, ApiError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 32 {
        return Err(ApiError::UnprocessableEntity(
            "partner code must be 1..=32 characters".to_string(),
        ));
    }
    Ok(trimmed)
}

/// Creates a customer in the active client's database.
#[post("/api/v1/treasury/customers")]
pub async fn create_customer(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreatePartnerRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = validate_partner_code(&body.code)?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "customer name must not be empty".to_string(),
        ));
    }
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO customers (company_id, code, name, tax_code) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(&client.company_id)
    .bind(code)
    .bind(name)
    .bind(body.tax_code.as_deref())
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("customer {code} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(PartnerDto {
        id,
        code: code.to_string(),
        name: name.to_string(),
        tax_code: body.tax_code.clone(),
    }))
}

/// Lists customers for the active client.
#[get("/api/v1/treasury/customers")]
pub async fn list_customers(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, Option<String>)>(
        "SELECT id, code, name, tax_code FROM customers WHERE company_id = $1 ORDER BY code",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<PartnerDto> = rows
        .into_iter()
        .map(|(id, code, name, tax_code)| PartnerDto {
            id,
            code,
            name,
            tax_code,
        })
        .collect();

    Ok(HttpResponse::Ok().json(items))
}

/// Creates a supplier in the active client's database.
#[post("/api/v1/treasury/suppliers")]
pub async fn create_supplier(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreatePartnerRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = validate_partner_code(&body.code)?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "supplier name must not be empty".to_string(),
        ));
    }
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO suppliers (company_id, code, name, tax_code) VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(&client.company_id)
    .bind(code)
    .bind(name)
    .bind(body.tax_code.as_deref())
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("supplier {code} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(PartnerDto {
        id,
        code: code.to_string(),
        name: name.to_string(),
        tax_code: body.tax_code.clone(),
    }))
}

/// Lists suppliers for the active client.
#[get("/api/v1/treasury/suppliers")]
pub async fn list_suppliers(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, Option<String>)>(
        "SELECT id, code, name, tax_code FROM suppliers WHERE company_id = $1 ORDER BY code",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<PartnerDto> = rows
        .into_iter()
        .map(|(id, code, name, tax_code)| PartnerDto {
            id,
            code,
            name,
            tax_code,
        })
        .collect();

    Ok(HttpResponse::Ok().json(items))
}

/// Registers a bank account for the active client.
#[post("/api/v1/treasury/bank-accounts")]
pub async fn create_bank_account(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateBankAccountRequest>,
) -> Result<HttpResponse, ApiError> {
    let account_number = body.account_number.trim();
    let bank_name = body.bank_name.trim();
    if account_number.is_empty() || bank_name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "account_number and bank_name must not be empty".to_string(),
        ));
    }
    let gl_code = body
        .gl_account_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("1121");

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO bank_accounts (company_id, account_number, bank_name, gl_account_code)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(&client.company_id)
    .bind(account_number)
    .bind(bank_name)
    .bind(gl_code)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("bank account {account_number} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(BankAccountDto {
        id,
        account_number: account_number.to_string(),
        bank_name: bank_name.to_string(),
        gl_account_code: gl_code.to_string(),
    }))
}

/// Lists bank accounts for the active client.
#[get("/api/v1/treasury/bank-accounts")]
pub async fn list_bank_accounts(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, String)>(
        "SELECT id, account_number, bank_name, gl_account_code
         FROM bank_accounts WHERE company_id = $1 ORDER BY account_number",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<BankAccountDto> = rows
        .into_iter()
        .map(
            |(id, account_number, bank_name, gl_account_code)| BankAccountDto {
                id,
                account_number,
                bank_name,
                gl_account_code,
            },
        )
        .collect();

    Ok(HttpResponse::Ok().json(items))
}

/// AR/AP-to-GL reconciliation summary.
#[derive(Debug, Serialize)]
pub struct ArApReconciliationDto {
    /// Net AR subledger balance.
    pub ar_subledger_balance: Decimal,
    /// Net AP subledger balance.
    pub ap_subledger_balance: Decimal,
}

/// Returns AR/AP subledger balances for reconciliation against GL `131` and `331`.
#[get("/api/v1/treasury/ar-ap/reconciliation")]
pub async fn ar_ap_reconciliation(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let ar = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(CASE WHEN direction = 'INCREASE' THEN amount ELSE -amount END), 0)
         FROM ar_ap_ledger WHERE company_id = $1 AND partner_type = 'CUSTOMER'",
    )
    .bind(&client.company_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ap = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(CASE WHEN direction = 'INCREASE' THEN amount ELSE -amount END), 0)
         FROM ar_ap_ledger WHERE company_id = $1 AND partner_type = 'SUPPLIER'",
    )
    .bind(&client.company_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(ArApReconciliationDto {
        ar_subledger_balance: ar,
        ap_subledger_balance: ap,
    }))
}

/// Per-partner AR/AP balance row for summary reporting.
#[derive(Debug, Serialize)]
pub struct PartnerBalanceDto {
    /// Partner ID.
    pub id: i64,
    /// Partner code.
    pub code: String,
    /// Partner display name.
    pub name: String,
    /// Partner tax code (MST), if recorded.
    pub tax_code: Option<String>,
    /// Net outstanding balance from `ar_ap_ledger`.
    pub balance: Decimal,
}

/// AR/AP summary and GL reconciliation DTO.
#[derive(Debug, Serialize)]
pub struct ArApSummaryDto {
    /// Customer receivable rows (`131`).
    pub ar: Vec<PartnerBalanceDto>,
    /// Supplier payable rows (`331`).
    pub ap: Vec<PartnerBalanceDto>,
    /// Sum of customer subledger balances.
    pub ar_subledger_total: Decimal,
    /// Posted GL balance for account `131*` (`debit - credit`).
    pub ar_gl_balance: Decimal,
    /// Whether `ar_subledger_total == ar_gl_balance`.
    pub ar_reconciled: bool,
    /// Sum of supplier subledger balances.
    pub ap_subledger_total: Decimal,
    /// Posted GL balance for account `331*` (`credit - debit`).
    pub ap_gl_balance: Decimal,
    /// Whether `ap_subledger_total == ap_gl_balance`.
    pub ap_reconciled: bool,
}

/// Returns `true` when subledger total equals the GL control account balance.
pub fn is_subledger_reconciled(subledger_total: Decimal, gl_balance: Decimal) -> bool {
    subledger_total == gl_balance
}

/// Returns per-partner AR/AP balances reconciled against GL `131*` and `331*`.
#[get("/api/v1/treasury/ar-ap/summary")]
pub async fn ar_ap_summary(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let ar_rows = sqlx::query_as::<_, (i64, String, String, Option<String>, Decimal)>(
        "SELECT c.id, c.code, c.name, c.tax_code,
                COALESCE(SUM(CASE WHEN l.direction = 'INCREASE' THEN l.amount ELSE -l.amount END), 0) AS balance
         FROM customers c
         LEFT JOIN ar_ap_ledger l
           ON l.company_id = c.company_id
          AND l.partner_type = 'CUSTOMER'
          AND l.partner_id = c.id
         WHERE c.company_id = $1
         GROUP BY c.id, c.code, c.name, c.tax_code
         ORDER BY c.code",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ap_rows = sqlx::query_as::<_, (i64, String, String, Option<String>, Decimal)>(
        "SELECT s.id, s.code, s.name, s.tax_code,
                COALESCE(SUM(CASE WHEN l.direction = 'INCREASE' THEN l.amount ELSE -l.amount END), 0) AS balance
         FROM suppliers s
         LEFT JOIN ar_ap_ledger l
           ON l.company_id = s.company_id
          AND l.partner_type = 'SUPPLIER'
          AND l.partner_id = s.id
         WHERE s.company_id = $1
         GROUP BY s.id, s.code, s.name, s.tax_code
         ORDER BY s.code",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ar_gl_balance = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.debit - l.credit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code LIKE '131%'",
    )
    .bind(&client.company_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ap_gl_balance = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(l.credit - l.debit), 0)
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND l.account_code LIKE '331%'",
    )
    .bind(&client.company_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ar: Vec<PartnerBalanceDto> = ar_rows
        .into_iter()
        .map(|(id, code, name, tax_code, balance)| PartnerBalanceDto {
            id,
            code,
            name,
            tax_code,
            balance,
        })
        .collect();
    let ap: Vec<PartnerBalanceDto> = ap_rows
        .into_iter()
        .map(|(id, code, name, tax_code, balance)| PartnerBalanceDto {
            id,
            code,
            name,
            tax_code,
            balance,
        })
        .collect();

    let ar_subledger_total: Decimal = ar.iter().map(|r| r.balance).sum();
    let ap_subledger_total: Decimal = ap.iter().map(|r| r.balance).sum();

    Ok(HttpResponse::Ok().json(ArApSummaryDto {
        ar,
        ap,
        ar_subledger_total,
        ar_gl_balance,
        ar_reconciled: is_subledger_reconciled(ar_subledger_total, ar_gl_balance),
        ap_subledger_total,
        ap_gl_balance,
        ap_reconciled: is_subledger_reconciled(ap_subledger_total, ap_gl_balance),
    }))
}

/// Request payload to record a customer cash/bank receipt (reduces AR `131`).
#[derive(Debug, Deserialize)]
pub struct CustomerReceiptRequest {
    /// Customer ID.
    pub customer_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Receipt amount (`> 0`).
    pub amount: Decimal,
    /// Cash or bank GL account (`1111` or `1121`, defaults to `1111`).
    pub cash_account_code: Option<String>,
    /// Optional bank account ID (`bank_accounts.id`); derives GL `112*` account when set.
    #[serde(default)]
    pub bank_account_id: Option<i64>,
    /// Description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Optional invoice-level AR allocations (UC-11).
    #[serde(default)]
    pub allocations: Option<Vec<AllocationInput>>,
}

/// Request payload to record a supplier cash/bank payment (reduces AP `331`).
#[derive(Debug, Deserialize)]
pub struct SupplierPaymentRequest {
    /// Supplier ID.
    pub supplier_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Payment amount (`> 0`).
    pub amount: Decimal,
    /// Cash or bank GL account (`1111` or `1121`, defaults to `1111`).
    pub cash_account_code: Option<String>,
    /// Optional bank account ID (`bank_accounts.id`); derives GL `112*` account when set.
    #[serde(default)]
    pub bank_account_id: Option<i64>,
    /// Description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Optional invoice-level AP allocations (UC-11).
    #[serde(default)]
    pub allocations: Option<Vec<AllocationInput>>,
}

fn validate_cash_or_bank_account(raw: Option<&str>) -> Result<String, ApiError> {
    let code = raw
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("1111");
    if code.starts_with("111") || code.starts_with("112") {
        Ok(code.to_string())
    } else {
        Err(ApiError::UnprocessableEntity(
            "cash_account_code must be a 111* cash or 112* bank account".to_string(),
        ))
    }
}

fn resolve_account_choice(
    bank_gl: Option<&str>,
    cash_code: Option<&str>,
) -> Result<String, ApiError> {
    let clean_cash = cash_code.map(str::trim).filter(|s| !s.is_empty());
    if let Some(bg) = bank_gl {
        let valid_bg = validate_cash_or_bank_account(Some(bg))?;
        if let Some(cc) = clean_cash
            && cc != valid_bg
        {
            return Err(ApiError::UnprocessableEntity(
                "cash_account_code conflicts with bank_account_id gl_account_code".to_string(),
            ));
        }
        return Ok(valid_bg);
    }
    validate_cash_or_bank_account(clean_cash)
}

async fn resolve_settlement_cash_account(
    tx: &mut sqlx::PgConnection,
    company_id: &str,
    bank_account_id: Option<i64>,
    cash_account_code: Option<&str>,
) -> Result<String, ApiError> {
    if let Some(bank_id) = bank_account_id {
        let bank_gl: Option<String> = sqlx::query_scalar(
            "SELECT gl_account_code FROM bank_accounts WHERE company_id = $1 AND id = $2",
        )
        .bind(company_id)
        .bind(bank_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        let gl = bank_gl
            .ok_or_else(|| ApiError::NotFound(format!("bank_account {bank_id} not found")))?;
        resolve_account_choice(Some(&gl), cash_account_code)
    } else {
        resolve_account_choice(None, cash_account_code)
    }
}

/// Posts a customer receipt (`Dr 111*/112*`, `Cr 131`) and decreases customer `ar_ap_ledger` atomically.
#[post("/api/v1/treasury/ar/receipts")]
pub async fn record_customer_receipt(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CustomerReceiptRequest>,
) -> Result<HttpResponse, ApiError> {
    if body.amount <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "amount must be > 0".to_string(),
        ));
    }
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let cash_acc = resolve_settlement_cash_account(
        &mut tx,
        &client.company_id,
        body.bank_account_id,
        body.cash_account_code.as_deref(),
    )
    .await?;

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

    let lines = vec![
        VoucherLineInput {
            account_code: cash_acc,
            debit: body.amount,
            credit: Decimal::ZERO,
        },
        VoucherLineInput {
            account_code: "131".to_string(),
            debit: Decimal::ZERO,
            credit: body.amount,
        },
    ];

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        &body.idempotency_key,
        &lines,
    )
    .await?;

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher": voucher,
            "customer_id": body.customer_id,
            "amount": body.amount,
            "replayed": true
        })));
    }

    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'CUSTOMER', $2, $3, $4, $5, 'DECREASE')",
    )
    .bind(&client.company_id)
    .bind(body.customer_id)
    .bind(voucher.id)
    .bind(body.posting_date)
    .bind(body.amount)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if let Some(allocs) = body.allocations.as_deref() {
        apply_allocations_in_tx(
            &mut tx,
            &client.company_id,
            "CUSTOMER",
            body.customer_id,
            voucher.id,
            body.amount,
            allocs,
        )
        .await?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'AR_RECEIPT', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(serde_json::json!({ "customer_id": body.customer_id, "amount": body.amount }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "voucher": voucher,
        "customer_id": body.customer_id,
        "amount": body.amount,
        "replayed": false
    })))
}

/// Posts a supplier payment (`Dr 331`, `Cr 111*/112*`) and decreases supplier `ar_ap_ledger` atomically.
#[post("/api/v1/treasury/ap/payments")]
pub async fn record_supplier_payment(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<SupplierPaymentRequest>,
) -> Result<HttpResponse, ApiError> {
    if body.amount <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "amount must be > 0".to_string(),
        ));
    }
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let cash_acc = resolve_settlement_cash_account(
        &mut tx,
        &client.company_id,
        body.bank_account_id,
        body.cash_account_code.as_deref(),
    )
    .await?;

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

    let lines = vec![
        VoucherLineInput {
            account_code: "331".to_string(),
            debit: body.amount,
            credit: Decimal::ZERO,
        },
        VoucherLineInput {
            account_code: cash_acc,
            debit: Decimal::ZERO,
            credit: body.amount,
        },
    ];

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        &body.idempotency_key,
        &lines,
    )
    .await?;

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher": voucher,
            "supplier_id": body.supplier_id,
            "amount": body.amount,
            "replayed": true
        })));
    }

    sqlx::query(
        "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
         VALUES ($1, 'SUPPLIER', $2, $3, $4, $5, 'DECREASE')",
    )
    .bind(&client.company_id)
    .bind(body.supplier_id)
    .bind(voucher.id)
    .bind(body.posting_date)
    .bind(body.amount)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if let Some(allocs) = body.allocations.as_deref() {
        apply_allocations_in_tx(
            &mut tx,
            &client.company_id,
            "SUPPLIER",
            body.supplier_id,
            voucher.id,
            body.amount,
            allocs,
        )
        .await?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'AP_PAYMENT', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher.id.to_string())
    .bind(serde_json::json!({ "supplier_id": body.supplier_id, "amount": body.amount }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "voucher": voucher,
        "supplier_id": body.supplier_id,
        "amount": body.amount,
        "replayed": false
    })))
}

/// Lists posted AR receipts and AP payments for the active client.
#[get("/api/v1/treasury/cash")]
pub async fn list_cash_transactions(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, NaiveDate, String, String, String, Decimal, String)>(
        "SELECT v.id, v.posting_date, v.voucher_number, a.action,
                COALESCE(c.name, s.name, '') AS partner,
                l.amount, v.status
         FROM vouchers v
         JOIN audit_logs a
           ON a.company_id = v.company_id
          AND a.entity_type = 'voucher'
          AND a.entity_id = v.id::text
          AND a.action IN ('AR_RECEIPT', 'AP_PAYMENT')
         JOIN ar_ap_ledger l
           ON l.company_id = v.company_id
          AND l.voucher_id = v.id
         LEFT JOIN customers c
           ON l.partner_type = 'CUSTOMER' AND c.company_id = v.company_id AND c.id = l.partner_id
         LEFT JOIN suppliers s
           ON l.partner_type = 'SUPPLIER' AND s.company_id = v.company_id AND s.id = l.partner_id
         WHERE v.company_id = $1
         ORDER BY v.posting_date DESC, v.id DESC
         LIMIT 100",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let result: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|(id, date, voucher_no, kind, partner, amount, status)| {
            serde_json::json!({
                "id": id,
                "date": date,
                "voucher_no": voucher_no,
                "kind": kind,
                "partner": partner,
                "amount": amount,
                "status": status
            })
        })
        .collect();

    Ok(HttpResponse::Ok().json(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partner_code_validation() {
        assert_eq!(validate_partner_code(" KH001 ").unwrap(), "KH001");
        assert!(validate_partner_code("   ").is_err());
        assert!(validate_partner_code(&"X".repeat(33)).is_err());
    }

    #[test]
    fn subledger_reconciliation_check() {
        assert!(is_subledger_reconciled(
            Decimal::new(88_000_000, 0),
            Decimal::new(88_000_000, 0),
        ));
        assert!(!is_subledger_reconciled(
            Decimal::new(88_000_000, 0),
            Decimal::new(87_500_000, 0),
        ));
    }

    #[test]
    fn resolve_account_choice_handles_bank_conflict_and_defaults() {
        assert_eq!(resolve_account_choice(None, None).unwrap(), "1111");
        assert_eq!(resolve_account_choice(Some("1121"), None).unwrap(), "1121");
        assert_eq!(
            resolve_account_choice(Some("1121"), Some("1121")).unwrap(),
            "1121"
        );
        assert!(resolve_account_choice(Some("1121"), Some("1111")).is_err());
        assert!(resolve_account_choice(Some("9999"), None).is_err());
    }
}
