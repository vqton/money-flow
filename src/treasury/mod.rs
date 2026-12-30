//! Treasury & Subledgers: Customers, Suppliers, Bank Accounts, and AR/AP reconciliation.

pub mod allocation;
pub mod clearing;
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

/// Request payload to record a customer cash/bank receipt (reduces AR `131`, optional `515`/`635` FX).
#[derive(Debug, Deserialize)]
pub struct CustomerReceiptRequest {
    /// Customer ID.
    pub customer_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Receipt amount in VND (`> 0`).
    pub amount: Decimal,
    /// Optional currency code (defaults to `VND`).
    #[serde(default)]
    pub currency_code: Option<String>,
    /// Optional foreign-currency amount (`> 0` when `currency_code != 'VND'`).
    #[serde(default)]
    pub foreign_amount: Option<Decimal>,
    /// Optional exchange rate to VND (`> 0` when `currency_code != 'VND'`).
    #[serde(default)]
    pub exchange_rate: Option<Decimal>,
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

/// Request payload to record a supplier cash/bank payment (reduces AP `331`, optional `515`/`635` FX).
#[derive(Debug, Deserialize)]
pub struct SupplierPaymentRequest {
    /// Supplier ID.
    pub supplier_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Payment amount in VND (`> 0`).
    pub amount: Decimal,
    /// Optional currency code (defaults to `VND`).
    #[serde(default)]
    pub currency_code: Option<String>,
    /// Optional foreign-currency amount (`> 0` when `currency_code != 'VND'`).
    #[serde(default)]
    pub foreign_amount: Option<Decimal>,
    /// Optional exchange rate to VND (`> 0` when `currency_code != 'VND'`).
    #[serde(default)]
    pub exchange_rate: Option<Decimal>,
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

#[allow(clippy::too_many_arguments)]
async fn execute_partner_settlement(
    control_pool: &PgPool,
    cfg: &AppConfig,
    user: &AuthenticatedUser,
    partner_type: &'static str,
    partner_id: i64,
    posting_date: NaiveDate,
    amount: Decimal,
    currency_code: Option<&str>,
    foreign_amount: Option<Decimal>,
    exchange_rate: Option<Decimal>,
    bank_account_id: Option<i64>,
    cash_account_code: Option<&str>,
    description: &str,
    idempotency_key: &str,
    allocations: Option<&[AllocationInput]>,
) -> Result<HttpResponse, ApiError> {
    if amount <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "amount must be > 0".to_string(),
        ));
    }
    let currency = currency_code
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("VND")
        .to_ascii_uppercase();
    let rate = exchange_rate.unwrap_or(Decimal::ONE);
    if rate <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "exchange_rate must be > 0".to_string(),
        ));
    }
    if currency != "VND" {
        let fx_amt = foreign_amount.ok_or_else(|| {
            ApiError::UnprocessableEntity(
                "foreign_amount is required when currency_code != 'VND'".to_string(),
            )
        })?;
        if fx_amt <= Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "foreign_amount must be > 0".to_string(),
            ));
        }
        let expected_vnd = (fx_amt * rate).round_dp(4);
        if amount != expected_vnd {
            return Err(ApiError::UnprocessableEntity(format!(
                "amount ({amount}) must equal foreign_amount * exchange_rate ({expected_vnd})"
            )));
        }
    }

    let client = ActiveClient::resolve(control_pool, cfg, user).await?;

    if let Some((
        existing_id,
        existing_num,
        existing_date,
        existing_period,
        existing_desc,
        existing_status,
    )) = sqlx::query_as::<_, (i64, String, NaiveDate, String, String, String)>(
        "SELECT id, voucher_number, posting_date, period_code, description, status
             FROM vouchers
             WHERE company_id = $1 AND idempotency_key = $2",
    )
    .bind(&client.company_id)
    .bind(idempotency_key)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        let ledger_match = sqlx::query_as::<_, (String, i64, String, Option<Decimal>, Decimal)>(
            "SELECT partner_type, partner_id, currency_code, foreign_amount, exchange_rate
             FROM ar_ap_ledger
             WHERE company_id = $1 AND voucher_id = $2",
        )
        .bind(&client.company_id)
        .bind(existing_id)
        .fetch_optional(&client.pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let (cash_amount, fx_gain_515, fx_loss_635): (Decimal, Decimal, Decimal) = sqlx::query_as(
            "SELECT COALESCE(SUM(CASE WHEN (account_code LIKE '111%' OR account_code LIKE '112%')
                                      THEN CASE WHEN $3 = 'CUSTOMER' THEN debit ELSE credit END
                                      ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN account_code = '515' THEN credit ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN account_code = '635' THEN debit ELSE 0 END), 0)
             FROM voucher_lines
             WHERE company_id = $1 AND voucher_id = $2",
        )
        .bind(&client.company_id)
        .bind(existing_id)
        .bind(partner_type)
        .fetch_one(&client.pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let matches_payload = existing_date == posting_date
            && existing_desc == description.trim()
            && cash_amount.normalize() == amount.normalize()
            && ledger_match.is_some_and(|(pt, pid, cur, fx, er)| {
                pt == partner_type
                    && pid == partner_id
                    && cur == currency
                    && fx.map(|d| d.normalize()) == foreign_amount.map(|d| d.normalize())
                    && er.normalize() == rate.normalize()
            });
        if !matches_payload {
            return Err(ApiError::Conflict(
                "IDEMPOTENCY_CONFLICT: idempotency_key already used with different settlement payload"
                    .to_string(),
            ));
        }
        let partner_json_key = if partner_type == "CUSTOMER" {
            "customer_id"
        } else {
            "supplier_id"
        };
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher": {
                "id": existing_id,
                "voucher_number": existing_num,
                "posting_date": existing_date,
                "period_code": existing_period,
                "description": existing_desc,
                "status": existing_status,
            },
            partner_json_key: partner_id,
            "amount": amount,
            "fx_gain_515": fx_gain_515,
            "fx_loss_635": fx_loss_635,
            "replayed": true
        })));
    }

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    crate::accounting_core::foundation::ensure_open_period(
        &mut tx,
        &client.company_id,
        posting_date,
    )
    .await?;

    let cash_acc = resolve_settlement_cash_account(
        &mut tx,
        &client.company_id,
        bank_account_id,
        cash_account_code,
    )
    .await?;

    let (partner_table, partner_label, partner_gl, audit_action, partner_json_key) =
        if partner_type == "CUSTOMER" {
            ("customers", "customer", "131", "AR_RECEIPT", "customer_id")
        } else {
            ("suppliers", "supplier", "331", "AP_PAYMENT", "supplier_id")
        };
    let partner_exists_sql =
        format!("SELECT COUNT(*) FROM {partner_table} WHERE company_id = $1 AND id = $2");
    let partner_exists = sqlx::query_scalar::<_, i64>(&partner_exists_sql)
        .bind(&client.company_id)
        .bind(partner_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    if partner_exists == 0 {
        return Err(ApiError::NotFound(format!(
            "{partner_label} {partner_id} not found"
        )));
    }

    let plan = allocation::plan_fx_allocations_in_tx(
        &mut tx,
        &client.company_id,
        partner_type,
        partner_id,
        &currency,
        foreign_amount,
        amount,
        rate,
        allocations.unwrap_or(&[]),
    )
    .await?;

    let allocated_settled_vnd: Decimal = plan
        .items
        .iter()
        .map(|i| i.booked_vnd + i.realized_fx_diff)
        .sum();
    let unallocated_vnd = amount - allocated_settled_vnd;
    let partner_ledger_vnd = plan.total_booked_vnd + unallocated_vnd;

    let mut lines = Vec::new();
    if partner_type == "CUSTOMER" {
        lines.push(VoucherLineInput {
            account_code: cash_acc,
            debit: amount,
            credit: Decimal::ZERO,
        });
        if plan.fx_loss_635 > Decimal::ZERO {
            lines.push(VoucherLineInput {
                account_code: "635".to_string(),
                debit: plan.fx_loss_635,
                credit: Decimal::ZERO,
            });
        }
        lines.push(VoucherLineInput {
            account_code: partner_gl.to_string(),
            debit: Decimal::ZERO,
            credit: partner_ledger_vnd,
        });
        if plan.fx_gain_515 > Decimal::ZERO {
            lines.push(VoucherLineInput {
                account_code: "515".to_string(),
                debit: Decimal::ZERO,
                credit: plan.fx_gain_515,
            });
        }
    } else {
        lines.push(VoucherLineInput {
            account_code: partner_gl.to_string(),
            debit: partner_ledger_vnd,
            credit: Decimal::ZERO,
        });
        if plan.fx_loss_635 > Decimal::ZERO {
            lines.push(VoucherLineInput {
                account_code: "635".to_string(),
                debit: plan.fx_loss_635,
                credit: Decimal::ZERO,
            });
        }
        lines.push(VoucherLineInput {
            account_code: cash_acc,
            debit: Decimal::ZERO,
            credit: amount,
        });
        if plan.fx_gain_515 > Decimal::ZERO {
            lines.push(VoucherLineInput {
                account_code: "515".to_string(),
                debit: Decimal::ZERO,
                credit: plan.fx_gain_515,
            });
        }
    }

    let (voucher, created) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        posting_date,
        description,
        idempotency_key,
        &lines,
    )
    .await?;

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "voucher": voucher,
            partner_json_key: partner_id,
            "amount": amount,
            "fx_gain_515": plan.fx_gain_515,
            "fx_loss_635": plan.fx_loss_635,
            "replayed": true
        })));
    }

    sqlx::query(
        "INSERT INTO ar_ap_ledger (
             company_id, partner_type, partner_id, voucher_id, posting_date,
             amount, direction, currency_code, foreign_amount, exchange_rate
         )
         VALUES ($1, $2, $3, $4, $5, $6, 'DECREASE', $7, $8, $9)",
    )
    .bind(&client.company_id)
    .bind(partner_type)
    .bind(partner_id)
    .bind(voucher.id)
    .bind(posting_date)
    .bind(partner_ledger_vnd)
    .bind(&currency)
    .bind(foreign_amount)
    .bind(rate)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    allocation::insert_planned_allocations_in_tx(
        &mut tx,
        &client.company_id,
        partner_type,
        partner_id,
        voucher.id,
        &plan.items,
    )
    .await?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, $3, 'voucher', $4, $5::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(audit_action)
    .bind(voucher.id.to_string())
    .bind(
        serde_json::json!({
            partner_json_key: partner_id,
            "amount": amount,
            "currency_code": currency,
            "fx_gain_515": plan.fx_gain_515,
            "fx_loss_635": plan.fx_loss_635
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({
        "voucher": voucher,
        partner_json_key: partner_id,
        "amount": amount,
        "fx_gain_515": plan.fx_gain_515,
        "fx_loss_635": plan.fx_loss_635,
        "replayed": false
    })))
}

/// Posts a customer receipt (`Dr 111*/112*`, `Cr 131`, optional `515`/`635`) and decreases customer `ar_ap_ledger` atomically.
#[post("/api/v1/treasury/ar/receipts")]
pub async fn record_customer_receipt(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CustomerReceiptRequest>,
) -> Result<HttpResponse, ApiError> {
    execute_partner_settlement(
        control_pool.get_ref(),
        cfg.get_ref(),
        &user,
        "CUSTOMER",
        body.customer_id,
        body.posting_date,
        body.amount,
        body.currency_code.as_deref(),
        body.foreign_amount,
        body.exchange_rate,
        body.bank_account_id,
        body.cash_account_code.as_deref(),
        &body.description,
        &body.idempotency_key,
        body.allocations.as_deref(),
    )
    .await
}

/// Posts a supplier payment (`Dr 331`, `Cr 111*/112*`, optional `515`/`635`) and decreases supplier `ar_ap_ledger` atomically.
#[post("/api/v1/treasury/ap/payments")]
pub async fn record_supplier_payment(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<SupplierPaymentRequest>,
) -> Result<HttpResponse, ApiError> {
    execute_partner_settlement(
        control_pool.get_ref(),
        cfg.get_ref(),
        &user,
        "SUPPLIER",
        body.supplier_id,
        body.posting_date,
        body.amount,
        body.currency_code.as_deref(),
        body.foreign_amount,
        body.exchange_rate,
        body.bank_account_id,
        body.cash_account_code.as_deref(),
        &body.description,
        &body.idempotency_key,
        body.allocations.as_deref(),
    )
    .await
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
