//! Client Onboarding: dedicated MariaDB provisioning, client migrations, and activation.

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
use sqlx::{MySqlPool, mysql::MySqlPoolOptions};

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

/// Builds a client MariaDB connection URL by replacing the database path in `control_database_url`.
fn client_database_url(cfg: &AppConfig, db_name: &str) -> Result<String, ApiError> {
    let base = cfg
        .control_database_url
        .rsplit_once('/')
        .map(|(prefix, _)| prefix)
        .ok_or_else(|| ApiError::Internal("invalid control_database_url".to_string()))?;
    Ok(format!("{base}/{db_name}"))
}

/// Provisions the dedicated MariaDB database for a client and runs embedded client migrations.
#[post("/api/v1/firm/clients/{company_id}/provision")]
pub async fn provision_client(
    pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let mst = normalize_mst(&path.into_inner())?;
    let db_name = resolve_client_db_name(pool.get_ref(), &mst).await?;

    // `db_name` is strictly derived from validated digits (`accounting_client_<mst>`).
    let create_sql = format!(
        "CREATE DATABASE IF NOT EXISTS `{db_name}` CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci"
    );
    sqlx::query(&create_sql)
        .execute(pool.get_ref())
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let client_url = client_database_url(cfg.get_ref(), &db_name)?;
    let client_pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&client_url)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::migrate!("./migrations/client")
        .run(&client_pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, company_id, action) VALUES (?, ?, 'PROVISION_CLIENT_DB')",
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
}

/// Runs readiness checks, writes `company_profile` in the client DB, and activates the client.
#[post("/api/v1/firm/clients/{company_id}/activate")]
pub async fn activate_client(
    pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
    body: web::Json<ActivateClientRequest>,
) -> Result<HttpResponse, ApiError> {
    let mst = normalize_mst(&path.into_inner())?;
    let regime = validate_regime_code(&body.regime_code)?;
    let fiscal_month = validate_fiscal_month(body.fiscal_year_start_month)?;
    let currency = body.functional_currency.trim();
    if currency.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "functional_currency must not be empty".to_string(),
        ));
    }

    let db_name = resolve_client_db_name(pool.get_ref(), &mst).await?;
    let legal_name = sqlx::query_scalar::<_, String>(
        "SELECT legal_name FROM client_companies WHERE company_id = ?",
    )
    .bind(&mst)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let client_url = client_database_url(cfg.get_ref(), &db_name)?;
    let client_pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&client_url)
        .await
        .map_err(|e| ApiError::UnprocessableEntity(format!("client DB not ready: {e}")))?;

    sqlx::query(
        "INSERT INTO company_profile (company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency)
         VALUES (?, ?, ?, ?, ?)
         ON DUPLICATE KEY UPDATE
           legal_name = VALUES(legal_name),
           regime_code = VALUES(regime_code),
           fiscal_year_start_month = VALUES(fiscal_year_start_month),
           functional_currency = VALUES(functional_currency)",
    )
    .bind(&mst)
    .bind(&legal_name)
    .bind(regime)
    .bind(fiscal_month)
    .bind(currency)
    .execute(&client_pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("UPDATE client_companies SET status = 'ACTIVE' WHERE company_id = ?")
        .bind(&mst)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, company_id, action) VALUES (?, ?, 'ACTIVATE_CLIENT')",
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
