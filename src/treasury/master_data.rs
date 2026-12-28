//! Master Data (UOMs, Departments, Employees) & Direct Cash/Bank Voucher Posting (Chặn 2A).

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
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Unit of Measure (Đơn vị tính) DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct UomDto {
    /// Internal ID.
    pub id: i64,
    /// Short UOM code (e.g. `CAI`, `KG`, `HOP`).
    pub code: String,
    /// Vietnamese display name.
    pub name: String,
    /// Active flag.
    pub is_active: bool,
}

/// Request payload to create a Unit of Measure.
#[derive(Debug, Deserialize)]
pub struct CreateUomRequest {
    /// Unique code within the client.
    pub code: String,
    /// Display name.
    pub name: String,
}

/// Lists all UOMs for the active client.
#[get("/api/v1/accounting/uoms")]
pub async fn list_uoms(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, UomDto>(
        "SELECT id, code, name, is_active FROM uoms WHERE company_id = $1 ORDER BY code ASC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Creates a Unit of Measure for the active client.
#[post("/api/v1/accounting/uoms")]
pub async fn create_uom(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateUomRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim().to_uppercase();
    let name = body.name.trim();
    if code.is_empty() || name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "uom code and name must not be empty".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let row = sqlx::query_as::<_, UomDto>(
        "INSERT INTO uoms (company_id, code, name)
         VALUES ($1, $2, $3)
         RETURNING id, code, name, is_active",
    )
    .bind(&client.company_id)
    .bind(&code)
    .bind(name)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("uom code '{code}' already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(row))
}

/// Department (Phòng ban / Bộ phận) DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct DepartmentDto {
    /// Internal ID.
    pub id: i64,
    /// Department code.
    pub code: String,
    /// Department name.
    pub name: String,
    /// Default expense GL account (`641`, `642`, `627`, etc.).
    pub default_expense_account: String,
    /// Active flag.
    pub is_active: bool,
}

/// Request payload to create a department.
#[derive(Debug, Deserialize)]
pub struct CreateDepartmentRequest {
    /// Unique department code.
    pub code: String,
    /// Department name.
    pub name: String,
    /// Optional default expense account (defaults to `642`).
    #[serde(default)]
    pub default_expense_account: Option<String>,
}

/// Lists departments for the active client.
#[get("/api/v1/mdm/departments")]
pub async fn list_departments(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, DepartmentDto>(
        "SELECT id, code, name, default_expense_account, is_active
         FROM departments
         WHERE company_id = $1
         ORDER BY code ASC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Creates a department for the active client.
#[post("/api/v1/mdm/departments")]
pub async fn create_department(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateDepartmentRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim().to_uppercase();
    let name = body.name.trim();
    if code.is_empty() || name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "department code and name must not be empty".to_string(),
        ));
    }
    let expense_acc = body
        .default_expense_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("642");

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let row = sqlx::query_as::<_, DepartmentDto>(
        "INSERT INTO departments (company_id, code, name, default_expense_account)
         VALUES ($1, $2, $3, $4)
         RETURNING id, code, name, default_expense_account, is_active",
    )
    .bind(&client.company_id)
    .bind(&code)
    .bind(name)
    .bind(expense_acc)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("department code '{code}' already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(row))
}

/// Employee (Nhân viên) DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct EmployeeDto {
    /// Internal ID.
    pub id: i64,
    /// Employee code.
    pub code: String,
    /// Full name.
    pub full_name: String,
    /// Optional department ID.
    pub department_id: Option<i64>,
    /// Contractual base salary.
    pub base_salary: Decimal,
    /// Social insurance salary base.
    pub insurance_salary: Decimal,
    /// Number of registered tax dependents.
    pub dependents_count: i32,
    /// Active flag.
    pub is_active: bool,
}

/// Request payload to create an employee.
#[derive(Debug, Deserialize)]
pub struct CreateEmployeeRequest {
    /// Unique employee code.
    pub code: String,
    /// Full name.
    pub full_name: String,
    /// Optional department ID.
    #[serde(default)]
    pub department_id: Option<i64>,
    /// Base salary (`>= 0`).
    pub base_salary: Decimal,
    /// Insurance contribution base (`>= 0`).
    pub insurance_salary: Decimal,
    /// Number of dependents (`>= 0`).
    #[serde(default)]
    pub dependents_count: i32,
}

/// Lists employees for the active client.
#[get("/api/v1/mdm/employees")]
pub async fn list_employees(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, EmployeeDto>(
        "SELECT id, code, full_name, department_id, base_salary, insurance_salary, dependents_count, is_active
         FROM employees
         WHERE company_id = $1
         ORDER BY code ASC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Creates an employee for the active client.
#[post("/api/v1/mdm/employees")]
pub async fn create_employee(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateEmployeeRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim().to_uppercase();
    let full_name = body.full_name.trim();
    if code.is_empty() || full_name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "employee code and full_name must not be empty".to_string(),
        ));
    }
    if body.base_salary < Decimal::ZERO
        || body.insurance_salary < Decimal::ZERO
        || body.dependents_count < 0
    {
        return Err(ApiError::UnprocessableEntity(
            "salary and dependents_count must be non-negative".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    if let Some(dept_id) = body.department_id {
        let dept_exists = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM departments WHERE company_id = $1 AND id = $2",
        )
        .bind(&client.company_id)
        .bind(dept_id)
        .fetch_one(&client.pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if dept_exists == 0 {
            return Err(ApiError::NotFound(format!(
                "department {dept_id} not found"
            )));
        }
    }

    let row = sqlx::query_as::<_, EmployeeDto>(
        "INSERT INTO employees (company_id, code, full_name, department_id, base_salary, insurance_salary, dependents_count)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING id, code, full_name, department_id, base_salary, insurance_salary, dependents_count, is_active",
    )
    .bind(&client.company_id)
    .bind(&code)
    .bind(full_name)
    .bind(body.department_id)
    .bind(body.base_salary)
    .bind(body.insurance_salary)
    .bind(body.dependents_count)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("employee code '{code}' already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(row))
}

/// Request payload to post a direct Cash/Bank voucher without Customer/Supplier subledger
/// (e.g. Owner capital contribution `4111`, bank fees `642`, tax/insurance payment `333`/`338`, employee advance `141`).
#[derive(Debug, Deserialize)]
pub struct DirectCashTxRequest {
    /// Transaction type: `CASH_IN`, `CASH_OUT`, `BANK_IN`, or `BANK_OUT`.
    pub tx_type: String,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Base amount excluding VAT (`> 0`).
    pub amount: Decimal,
    /// Optional cash/bank GL account (`111*` or `112*`); defaults to `1111` or `1121`.
    #[serde(default)]
    pub cash_account_code: Option<String>,
    /// Counterpart GL account (e.g. `4111`, `642`, `141`, `3334`, `3383`).
    pub counterpart_account: String,
    /// Optional VAT amount (`>= 0`).
    #[serde(default)]
    pub vat_amount: Option<Decimal>,
    /// Optional VAT GL account (defaults to `1331` for `*_OUT`, `3331` for `*_IN`).
    #[serde(default)]
    pub vat_account_code: Option<String>,
    /// Description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Optional e-invoice serial.
    #[serde(default)]
    pub invoice_serial: Option<String>,
    /// Optional e-invoice number.
    #[serde(default)]
    pub invoice_no: Option<String>,
    /// Optional e-invoice date.
    #[serde(default)]
    pub invoice_date: Option<NaiveDate>,
    /// Optional counterparty tax code (MST).
    #[serde(default)]
    pub partner_tax_code: Option<String>,
}

/// Response DTO for a direct Cash/Bank voucher.
#[derive(Debug, Serialize)]
pub struct DirectCashTxResponse {
    /// Posted voucher.
    pub voucher: VoucherDto,
    /// Transaction type.
    pub tx_type: String,
    /// Total cash/bank amount (`amount + vat_amount`).
    pub total_amount: Decimal,
    /// Whether this was an idempotent replay.
    pub replayed: bool,
}

/// Builds balanced double-entry lines for a direct cash/bank transaction.
pub fn build_direct_cash_lines(
    tx_type: &str,
    cash_account: &str,
    counterpart_account: &str,
    amount: Decimal,
    vat_amount: Decimal,
    vat_account: &str,
) -> Result<(Vec<VoucherLineInput>, Decimal), ApiError> {
    if amount <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "amount must be > 0".to_string(),
        ));
    }
    if vat_amount < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "vat_amount must be >= 0".to_string(),
        ));
    }
    let counterpart = counterpart_account.trim();
    if counterpart.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "counterpart_account must not be empty".to_string(),
        ));
    }
    let total = amount + vat_amount;
    let is_inflow = match tx_type {
        "CASH_IN" | "BANK_IN" => true,
        "CASH_OUT" | "BANK_OUT" => false,
        _ => {
            return Err(ApiError::UnprocessableEntity(
                "tx_type must be CASH_IN, CASH_OUT, BANK_IN, or BANK_OUT".to_string(),
            ));
        }
    };

    let mut lines = Vec::new();
    if is_inflow {
        lines.push(VoucherLineInput {
            account_code: cash_account.to_string(),
            debit: total,
            credit: Decimal::ZERO,
        });
        lines.push(VoucherLineInput {
            account_code: counterpart.to_string(),
            debit: Decimal::ZERO,
            credit: amount,
        });
        if vat_amount > Decimal::ZERO {
            lines.push(VoucherLineInput {
                account_code: vat_account.to_string(),
                debit: Decimal::ZERO,
                credit: vat_amount,
            });
        }
    } else {
        lines.push(VoucherLineInput {
            account_code: counterpart.to_string(),
            debit: amount,
            credit: Decimal::ZERO,
        });
        if vat_amount > Decimal::ZERO {
            lines.push(VoucherLineInput {
                account_code: vat_account.to_string(),
                debit: vat_amount,
                credit: Decimal::ZERO,
            });
        }
        lines.push(VoucherLineInput {
            account_code: cash_account.to_string(),
            debit: Decimal::ZERO,
            credit: total,
        });
    }

    Ok((lines, total))
}

/// Posts a direct cash/bank receipt or payment voucher (`CASH_IN`, `CASH_OUT`, `BANK_IN`, `BANK_OUT`).
#[post("/api/v1/treasury/cash/transactions")]
pub async fn post_direct_cash_transaction(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<DirectCashTxRequest>,
) -> Result<HttpResponse, ApiError> {
    let tx_type = body.tx_type.trim().to_uppercase();
    let default_cash = if tx_type.starts_with("BANK_") {
        "1121"
    } else {
        "1111"
    };
    let cash_account = body
        .cash_account_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_cash);
    if !cash_account.starts_with("111") && !cash_account.starts_with("112") {
        return Err(ApiError::UnprocessableEntity(
            "cash_account_code must be a 111* cash or 112* bank account".to_string(),
        ));
    }

    let vat_amount = body.vat_amount.unwrap_or(Decimal::ZERO);
    let default_vat = if tx_type.ends_with("_IN") {
        "3331"
    } else {
        "1331"
    };
    let vat_account = body
        .vat_account_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_vat);

    let (lines, total_amount) = build_direct_cash_lines(
        &tx_type,
        cash_account,
        &body.counterpart_account,
        body.amount,
        vat_amount,
        vat_account,
    )?;

    let einvoice = EInvoiceMeta {
        invoice_serial: body.invoice_serial.clone(),
        invoice_no: body.invoice_no.clone(),
        invoice_date: body.invoice_date,
        partner_tax_code: body.partner_tax_code.clone(),
    };

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (voucher, created) = post_voucher_with_einvoice_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        &body.idempotency_key,
        &lines,
        Some(&einvoice),
    )
    .await?;

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(DirectCashTxResponse {
            voucher,
            tx_type,
            total_amount,
            replayed: true,
        }));
    }

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(DirectCashTxResponse {
        voucher,
        tx_type,
        total_amount,
        replayed: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_cash_in_with_vat_balances() {
        let (lines, total) = build_direct_cash_lines(
            "BANK_IN",
            "1121",
            "5111",
            Decimal::new(10_000_000, 0),
            Decimal::new(1_000_000, 0),
            "3331",
        )
        .unwrap();
        assert_eq!(total, Decimal::new(11_000_000, 0));
        let debits: Decimal = lines.iter().map(|l| l.debit).sum();
        let credits: Decimal = lines.iter().map(|l| l.credit).sum();
        assert_eq!(debits, credits);
        assert_eq!(debits, total);
    }

    #[test]
    fn direct_cash_out_rejects_invalid_type() {
        let err = build_direct_cash_lines(
            "TRANSFER",
            "1111",
            "642",
            Decimal::new(100, 0),
            Decimal::ZERO,
            "1331",
        )
        .unwrap_err();
        assert!(matches!(err, ApiError::UnprocessableEntity(_)));
    }
}
