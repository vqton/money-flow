//! Client Onboarding: dedicated PostgreSQL provisioning, client migrations, and activation.

use crate::{
    config::AppConfig,
    error::ApiError,
    firm::{
        auth::AuthenticatedUser,
        registry::{normalize_mst, resolve_client_db_name},
    },
};
use actix_web::{HttpResponse, post, web};
use serde::Deserialize;
use sqlx::{PgPool, postgres::PgPoolOptions};

/// Validates an accounting regime code (`TT99_2025` or `TT133_2016`).
pub fn validate_regime_code(code: &str) -> Result<&str, ApiError> {
    match code {
        "TT99_2025" | "TT133_2016" => Ok(code),
        _ => Err(ApiError::UnprocessableEntity(
            "regime_code must be TT99_2025 or TT133_2016".to_string(),
        )),
    }
}

/// Validates fiscal year start month (`1..=12`).
pub fn validate_fiscal_month(month: u8) -> Result<u8, ApiError> {
    if (1..=12).contains(&month) {
        Ok(month)
    } else {
        Err(ApiError::UnprocessableEntity(
            "fiscal_year_start_month must be between 1 and 12".to_string(),
        ))
    }
}

/// Builds a client PostgreSQL connection URL by replacing the database path in `control_database_url`.
fn client_database_url(cfg: &AppConfig, db_name: &str) -> Result<String, ApiError> {
    let base = cfg
        .control_database_url
        .rsplit_once('/')
        .map(|(prefix, _)| prefix)
        .ok_or_else(|| ApiError::Internal("invalid control_database_url".to_string()))?;
    Ok(format!("{base}/{db_name}"))
}

/// Provisions the dedicated PostgreSQL database for a client and runs embedded client migrations.
#[post("/api/v1/firm/clients/{company_id}/provision")]
pub async fn provision_client(
    pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let mst = normalize_mst(&path.into_inner())?;
    crate::firm::auth::require_admin(&user)?;
    let db_name = resolve_client_db_name(pool.get_ref(), &mst).await?;

    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM pg_database WHERE datname = $1)",
    )
    .bind(&db_name)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if !exists {
        // `db_name` is strictly derived from validated digits (`accounting_client_<mst>`).
        let create_sql = format!(r#"CREATE DATABASE "{db_name}" ENCODING 'UTF8'"#);
        sqlx::query(&create_sql)
            .execute(pool.get_ref())
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    let client_url = client_database_url(cfg.get_ref(), &db_name)?;
    let client_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&client_url)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, company_id, action) VALUES ($1, $2, 'PROVISION_CLIENT_DB')",
    )
    .bind(user.user_id)
    .bind(&mst)
    .execute(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "company_id": mst,
        "database_name": db_name,
        "provisioned": true
    })))
}

/// Request payload to configure and activate a client company.
#[derive(Debug, Deserialize)]
pub struct ActivateClientRequest {
    /// Applicable accounting regime (`TT99_2025` or `TT133_2016`).
    pub regime_code: String,
    /// Fiscal year start month (`1..=12`).
    pub fiscal_year_start_month: u8,
    /// Functional currency (default `VND`).
    pub functional_currency: String,
    /// Statutory minimum wage region (`1..=4`, default `1`).
    #[serde(default)]
    pub wage_region: Option<i16>,
}

fn validate_wage_region(region: Option<i16>) -> Result<i16, ApiError> {
    let val = region.unwrap_or(1);
    if !(1..=4).contains(&val) {
        return Err(ApiError::UnprocessableEntity(
            "wage_region must be between 1 and 4".to_string(),
        ));
    }
    Ok(val)
}

/// Runs readiness checks, writes `company_profile` in the client DB, and activates the client.
#[post("/api/v1/firm/clients/{company_id}/activate")]
pub async fn activate_client(
    pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
    body: web::Json<ActivateClientRequest>,
) -> Result<HttpResponse, ApiError> {
    let mst = normalize_mst(&path.into_inner())?;
    crate::firm::auth::require_admin(&user)?;
    let regime = validate_regime_code(&body.regime_code)?;
    let fiscal_month = validate_fiscal_month(body.fiscal_year_start_month)?;
    let wage_region = validate_wage_region(body.wage_region)?;
    let currency = body.functional_currency.trim();
    if currency.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "functional_currency must not be empty".to_string(),
        ));
    }

    let db_name = resolve_client_db_name(pool.get_ref(), &mst).await?;
    let legal_name = sqlx::query_scalar::<_, String>(
        "SELECT legal_name FROM client_companies WHERE company_id = $1",
    )
    .bind(&mst)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let client_url = client_database_url(cfg.get_ref(), &db_name)?;
    let client_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&client_url)
        .await
        .map_err(|e| {
            tracing::warn!(company_id = %mst, error = %e, "client DB not ready during activate");
            ApiError::UnprocessableEntity("client DB not ready".to_string())
        })?;

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency, wage_region)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (company_id) DO UPDATE SET
           legal_name = EXCLUDED.legal_name,
           regime_code = EXCLUDED.regime_code,
           fiscal_year_start_month = EXCLUDED.fiscal_year_start_month,
           functional_currency = EXCLUDED.functional_currency,
           wage_region = EXCLUDED.wage_region",
    )
    .bind(&mst)
    .bind(&legal_name)
    .bind(regime)
    .bind(fiscal_month as i16)
    .bind(currency)
    .bind(wage_region)
    .execute(&client_pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("UPDATE client_companies SET status = 'ACTIVE' WHERE company_id = $1")
        .bind(&mst)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, company_id, action) VALUES ($1, $2, 'ACTIVATE_CLIENT')",
    )
    .bind(user.user_id)
    .bind(&mst)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "company_id": mst,
        "status": "ACTIVE",
        "regime_code": regime
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regime_validation_accepts_tt99_and_tt133() {
        assert_eq!(validate_regime_code("TT99_2025").unwrap(), "TT99_2025");
        assert_eq!(validate_regime_code("TT133_2016").unwrap(), "TT133_2016");
        assert!(validate_regime_code("TT200_2014").is_err());
    }

    #[test]
    fn fiscal_month_validation_enforces_1_to_12() {
        assert_eq!(validate_fiscal_month(1).unwrap(), 1);
        assert_eq!(validate_fiscal_month(12).unwrap(), 12);
        assert!(validate_fiscal_month(0).is_err());
        assert!(validate_fiscal_month(13).is_err());
    }
}
