//! Customer (`131`) & Supplier (`331`) master data CRUD + extended attributes.

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, patch, post, web};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

/// Partner DTO (Customer or Supplier — kept strictly separate per statutory rules).
#[derive(Debug, Serialize, FromRow)]
pub struct PartnerDto {
    /// Internal partner ID.
    pub id: i64,
    /// Partner code.
    pub code: String,
    /// Legal/display name.
    pub name: String,
    /// Optional Tax Code (MST).
    pub tax_code: Option<String>,
    /// Short / abbreviated name.
    pub short_name: Option<String>,
    /// Level-1 Vietnamese address (`Tỉnh / Thành phố`).
    pub province: Option<String>,
    /// Level-2 Vietnamese address (`Phường/Xã, Đường, Số nhà`).
    pub ward_street: Option<String>,
    /// Partner classification group.
    pub partner_group: Option<String>,
    /// Payment term days (`>= 0`).
    pub payment_term_days: i32,
    /// Maximum credit limit (`>= 0`, `0` = unlimited).
    pub credit_limit: Decimal,
    /// Partner bank account number.
    pub bank_account: Option<String>,
    /// Partner bank name.
    pub bank_name: Option<String>,
    /// Partner bank branch.
    pub bank_branch: Option<String>,
    /// Primary contact person.
    pub contact_name: Option<String>,
    /// Contact person title.
    pub contact_title: Option<String>,
    /// Contact phone number.
    pub phone: Option<String>,
    /// E-invoice recipient email.
    pub email: Option<String>,
    /// Free-text notes.
    pub notes: Option<String>,
}

/// Request payload to create or update a customer or supplier.
#[derive(Debug, Deserialize)]
pub struct PartnerUpsertRequest {
    /// Unique partner code within the client (`1..=32` chars).
    pub code: String,
    /// Partner legal/display name.
    pub name: String,
    /// Optional Tax Code (MST).
    #[serde(default)]
    pub tax_code: Option<String>,
    /// Short / abbreviated name.
    #[serde(default)]
    pub short_name: Option<String>,
    /// Level-1 Vietnamese address (`Tỉnh / Thành phố`).
    #[serde(default)]
    pub province: Option<String>,
    /// Level-2 Vietnamese address (`Phường/Xã, Đường, Số nhà`).
    #[serde(default)]
    pub ward_street: Option<String>,
    /// Partner classification group.
    #[serde(default)]
    pub partner_group: Option<String>,
    /// Payment term days (`>= 0`, default `0`).
    #[serde(default)]
    pub payment_term_days: Option<i32>,
    /// Maximum credit limit (`>= 0`, default `0`).
    #[serde(default)]
    pub credit_limit: Option<Decimal>,
    /// Partner bank account number.
    #[serde(default)]
    pub bank_account: Option<String>,
    /// Partner bank name.
    #[serde(default)]
    pub bank_name: Option<String>,
    /// Partner bank branch.
    #[serde(default)]
    pub bank_branch: Option<String>,
    /// Primary contact person.
    #[serde(default)]
    pub contact_name: Option<String>,
    /// Contact person title.
    #[serde(default)]
    pub contact_title: Option<String>,
    /// Contact phone number.
    #[serde(default)]
    pub phone: Option<String>,
    /// E-invoice recipient email.
    #[serde(default)]
    pub email: Option<String>,
    /// Free-text notes.
    #[serde(default)]
    pub notes: Option<String>,
}

/// Backwards-compatible alias for partner creation requests.
pub type CreatePartnerRequest = PartnerUpsertRequest;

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

fn trim_opt(raw: &Option<String>) -> Option<String> {
    raw.as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

struct ValidatedPartnerInput {
    code: String,
    name: String,
    tax_code: Option<String>,
    short_name: Option<String>,
    province: Option<String>,
    ward_street: Option<String>,
    partner_group: Option<String>,
    payment_term_days: i32,
    credit_limit: Decimal,
    bank_account: Option<String>,
    bank_name: Option<String>,
    bank_branch: Option<String>,
    contact_name: Option<String>,
    contact_title: Option<String>,
    phone: Option<String>,
    email: Option<String>,
    notes: Option<String>,
}

fn validate_partner_upsert(
    body: &PartnerUpsertRequest,
    entity_label: &str,
) -> Result<ValidatedPartnerInput, ApiError> {
    let code = validate_partner_code(&body.code)?.to_string();
    let name = body.name.trim().to_string();
    if name.is_empty() {
        return Err(ApiError::UnprocessableEntity(format!(
            "{entity_label} name must not be empty"
        )));
    }
    let payment_term_days = body.payment_term_days.unwrap_or(0);
    if payment_term_days < 0 {
        return Err(ApiError::UnprocessableEntity(
            "payment_term_days must be >= 0".to_string(),
        ));
    }
    let credit_limit = body.credit_limit.unwrap_or(Decimal::ZERO);
    if credit_limit < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "credit_limit must be >= 0".to_string(),
        ));
    }
    Ok(ValidatedPartnerInput {
        code,
        name,
        tax_code: trim_opt(&body.tax_code),
        short_name: trim_opt(&body.short_name),
        province: trim_opt(&body.province),
        ward_street: trim_opt(&body.ward_street),
        partner_group: trim_opt(&body.partner_group),
        payment_term_days,
        credit_limit,
        bank_account: trim_opt(&body.bank_account),
        bank_name: trim_opt(&body.bank_name),
        bank_branch: trim_opt(&body.bank_branch),
        contact_name: trim_opt(&body.contact_name),
        contact_title: trim_opt(&body.contact_title),
        phone: trim_opt(&body.phone),
        email: trim_opt(&body.email),
        notes: trim_opt(&body.notes),
    })
}

const PARTNER_COLUMNS: &str = "id, code, name, tax_code, short_name, province, ward_street, partner_group, \
    payment_term_days, credit_limit, bank_account, bank_name, bank_branch, \
    contact_name, contact_title, phone, email, notes";

fn map_partner_db_err(e: sqlx::Error, entity_label: &str, code: &str) -> ApiError {
    match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("{entity_label} {code} already exists"))
        }
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("22001") => {
            ApiError::UnprocessableEntity(
                "one or more partner fields exceed maximum allowed length".to_string(),
            )
        }
        _ => ApiError::Internal(e.to_string()),
    }
}

async fn create_partner_in_table(
    control_pool: &PgPool,
    cfg: &AppConfig,
    user: &AuthenticatedUser,
    body: &PartnerUpsertRequest,
    table: &str,
    entity_label: &str,
) -> Result<HttpResponse, ApiError> {
    let input = validate_partner_upsert(body, entity_label)?;
    let client = ActiveClient::resolve(control_pool, cfg, user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let sql = format!(
        "INSERT INTO {table} (
            company_id, code, name, tax_code, short_name, province, ward_street, partner_group,
            payment_term_days, credit_limit, bank_account, bank_name, bank_branch,
            contact_name, contact_title, phone, email, notes
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
         RETURNING {PARTNER_COLUMNS}"
    );

    let dto = sqlx::query_as::<_, PartnerDto>(&sql)
        .bind(&client.company_id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(&input.tax_code)
        .bind(&input.short_name)
        .bind(&input.province)
        .bind(&input.ward_street)
        .bind(&input.partner_group)
        .bind(input.payment_term_days)
        .bind(input.credit_limit)
        .bind(&input.bank_account)
        .bind(&input.bank_name)
        .bind(&input.bank_branch)
        .bind(&input.contact_name)
        .bind(&input.contact_title)
        .bind(&input.phone)
        .bind(&input.email)
        .bind(&input.notes)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| map_partner_db_err(e, entity_label, &input.code))?;

    let create_action = if table == "customers" {
        "CREATE_CUSTOMER"
    } else {
        "CREATE_SUPPLIER"
    };
    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, $3, $4, $5, $6::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(create_action)
    .bind(table)
    .bind(dto.id.to_string())
    .bind(
        serde_json::json!({
            "code": dto.code,
            "name": dto.name,
            "tax_code": dto.tax_code,
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(dto))
}

async fn list_partners_in_table(
    control_pool: &PgPool,
    cfg: &AppConfig,
    user: &AuthenticatedUser,
    table: &str,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool, cfg, user).await?;
    let sql = format!("SELECT {PARTNER_COLUMNS} FROM {table} WHERE company_id = $1 ORDER BY code");
    let items = sqlx::query_as::<_, PartnerDto>(&sql)
        .bind(&client.company_id)
        .fetch_all(&client.pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(items))
}

#[allow(clippy::too_many_arguments)]
async fn update_partner_in_table(
    control_pool: &PgPool,
    cfg: &AppConfig,
    user: &AuthenticatedUser,
    partner_id: i64,
    body: &PartnerUpsertRequest,
    table: &str,
    entity_label: &str,
    audit_action: &str,
) -> Result<HttpResponse, ApiError> {
    let input = validate_partner_upsert(body, entity_label)?;
    let client = ActiveClient::resolve(control_pool, cfg, user).await?;

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let sql = format!(
        "UPDATE {table}
         SET code = $3, name = $4, tax_code = $5, short_name = $6, province = $7,
             ward_street = $8, partner_group = $9, payment_term_days = $10, credit_limit = $11,
             bank_account = $12, bank_name = $13, bank_branch = $14, contact_name = $15,
             contact_title = $16, phone = $17, email = $18, notes = $19
         WHERE company_id = $1 AND id = $2
         RETURNING {PARTNER_COLUMNS}"
    );

    let updated = sqlx::query_as::<_, PartnerDto>(&sql)
        .bind(&client.company_id)
        .bind(partner_id)
        .bind(&input.code)
        .bind(&input.name)
        .bind(&input.tax_code)
        .bind(&input.short_name)
        .bind(&input.province)
        .bind(&input.ward_street)
        .bind(&input.partner_group)
        .bind(input.payment_term_days)
        .bind(input.credit_limit)
        .bind(&input.bank_account)
        .bind(&input.bank_name)
        .bind(&input.bank_branch)
        .bind(&input.contact_name)
        .bind(&input.contact_title)
        .bind(&input.phone)
        .bind(&input.email)
        .bind(&input.notes)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| map_partner_db_err(e, entity_label, &input.code))?;

    let dto = updated
        .ok_or_else(|| ApiError::NotFound(format!("{entity_label} {partner_id} not found")))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, $3, $4, $5, $6::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(audit_action)
    .bind(table)
    .bind(partner_id.to_string())
    .bind(
        serde_json::json!({
            "code": dto.code,
            "name": dto.name,
            "tax_code": dto.tax_code,
            "credit_limit": dto.credit_limit,
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(dto))
}

/// Creates a customer in the active client's database.
#[post("/api/v1/treasury/customers")]
pub async fn create_customer(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreatePartnerRequest>,
) -> Result<HttpResponse, ApiError> {
    create_partner_in_table(
        control_pool.get_ref(),
        cfg.get_ref(),
        &user,
        &body,
        "customers",
        "customer",
    )
    .await
}

/// Lists customers for the active client.
#[get("/api/v1/treasury/customers")]
pub async fn list_customers(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    list_partners_in_table(control_pool.get_ref(), cfg.get_ref(), &user, "customers").await
}

/// Updates an existing customer in the active client's database.
#[patch("/api/v1/treasury/customers/{id}")]
pub async fn update_customer(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<PartnerUpsertRequest>,
) -> Result<HttpResponse, ApiError> {
    update_partner_in_table(
        control_pool.get_ref(),
        cfg.get_ref(),
        &user,
        path.into_inner(),
        &body,
        "customers",
        "customer",
        "UPDATE_CUSTOMER",
    )
    .await
}

/// Creates a supplier in the active client's database.
#[post("/api/v1/treasury/suppliers")]
pub async fn create_supplier(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreatePartnerRequest>,
) -> Result<HttpResponse, ApiError> {
    create_partner_in_table(
        control_pool.get_ref(),
        cfg.get_ref(),
        &user,
        &body,
        "suppliers",
        "supplier",
    )
    .await
}

/// Lists suppliers for the active client.
#[get("/api/v1/treasury/suppliers")]
pub async fn list_suppliers(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    list_partners_in_table(control_pool.get_ref(), cfg.get_ref(), &user, "suppliers").await
}

/// Updates an existing supplier in the active client's database.
#[patch("/api/v1/treasury/suppliers/{id}")]
pub async fn update_supplier(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<PartnerUpsertRequest>,
) -> Result<HttpResponse, ApiError> {
    update_partner_in_table(
        control_pool.get_ref(),
        cfg.get_ref(),
        &user,
        path.into_inner(),
        &body,
        "suppliers",
        "supplier",
        "UPDATE_SUPPLIER",
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_partner_upsert_rejects_negative_credit_limit_and_payment_days() {
        let base = PartnerUpsertRequest {
            code: "KH01".to_string(),
            name: "Cty Test".to_string(),
            tax_code: None,
            short_name: None,
            province: None,
            ward_street: None,
            partner_group: None,
            payment_term_days: Some(-1),
            credit_limit: None,
            bank_account: None,
            bank_name: None,
            bank_branch: None,
            contact_name: None,
            contact_title: None,
            phone: None,
            email: None,
            notes: None,
        };
        assert!(validate_partner_upsert(&base, "customer").is_err());

        let neg_limit = PartnerUpsertRequest {
            payment_term_days: Some(30),
            credit_limit: Some(Decimal::new(-100, 0)),
            ..base
        };
        assert!(validate_partner_upsert(&neg_limit, "customer").is_err());
    }
}
