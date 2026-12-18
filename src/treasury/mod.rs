//! Treasury & Subledgers: Customers, Suppliers, Bank Accounts, and AR/AP reconciliation.

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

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
    control_pool: web::Data<MySqlPool>,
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

    let res =
        sqlx::query("INSERT INTO customers (company_id, code, name, tax_code) VALUES (?, ?, ?, ?)")
            .bind(&client.company_id)
            .bind(code)
            .bind(name)
            .bind(body.tax_code.as_deref())
            .execute(&client.pool)
            .await
            .map_err(|e| match &e {
                sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("1062") => {
                    ApiError::UnprocessableEntity(format!("customer {code} already exists"))
                }
                _ => ApiError::Internal(e.to_string()),
            })?;

    Ok(HttpResponse::Created().json(PartnerDto {
        id: res.last_insert_id() as i64,
        code: code.to_string(),
        name: name.to_string(),
        tax_code: body.tax_code.clone(),
    }))
}

/// Lists customers for the active client.
#[get("/api/v1/treasury/customers")]
pub async fn list_customers(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, Option<String>)>(
        "SELECT id, code, name, tax_code FROM customers WHERE company_id = ? ORDER BY code",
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
    control_pool: web::Data<MySqlPool>,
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

    let res =
        sqlx::query("INSERT INTO suppliers (company_id, code, name, tax_code) VALUES (?, ?, ?, ?)")
            .bind(&client.company_id)
            .bind(code)
            .bind(name)
            .bind(body.tax_code.as_deref())
            .execute(&client.pool)
            .await
            .map_err(|e| match &e {
                sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("1062") => {
                    ApiError::UnprocessableEntity(format!("supplier {code} already exists"))
                }
                _ => ApiError::Internal(e.to_string()),
            })?;

    Ok(HttpResponse::Created().json(PartnerDto {
        id: res.last_insert_id() as i64,
        code: code.to_string(),
        name: name.to_string(),
        tax_code: body.tax_code.clone(),
    }))
}

/// Lists suppliers for the active client.
#[get("/api/v1/treasury/suppliers")]
pub async fn list_suppliers(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, Option<String>)>(
        "SELECT id, code, name, tax_code FROM suppliers WHERE company_id = ? ORDER BY code",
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
    control_pool: web::Data<MySqlPool>,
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
    let res = sqlx::query(
        "INSERT INTO bank_accounts (company_id, account_number, bank_name, gl_account_code)
         VALUES (?, ?, ?, ?)",
    )
    .bind(&client.company_id)
    .bind(account_number)
    .bind(bank_name)
    .bind(gl_code)
    .execute(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("1062") => {
            ApiError::UnprocessableEntity(format!("bank account {account_number} already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(BankAccountDto {
        id: res.last_insert_id() as i64,
        account_number: account_number.to_string(),
        bank_name: bank_name.to_string(),
        gl_account_code: gl_code.to_string(),
    }))
}

/// Lists bank accounts for the active client.
#[get("/api/v1/treasury/bank-accounts")]
pub async fn list_bank_accounts(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, String)>(
        "SELECT id, account_number, bank_name, gl_account_code
         FROM bank_accounts WHERE company_id = ? ORDER BY account_number",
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
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let ar = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(CASE WHEN direction = 'INCREASE' THEN amount ELSE -amount END), 0)
         FROM ar_ap_ledger WHERE company_id = ? AND partner_type = 'CUSTOMER'",
    )
    .bind(&client.company_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let ap = sqlx::query_scalar::<_, Decimal>(
        "SELECT COALESCE(SUM(CASE WHEN direction = 'INCREASE' THEN amount ELSE -amount END), 0)
         FROM ar_ap_ledger WHERE company_id = ? AND partner_type = 'SUPPLIER'",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partner_code_validation() {
        assert_eq!(validate_partner_code(" KH001 ").unwrap(), "KH001");
        assert!(validate_partner_code("   ").is_err());
        assert!(validate_partner_code(&"X".repeat(33)).is_err());
    }
}
