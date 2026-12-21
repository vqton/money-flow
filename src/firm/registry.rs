//! Client company registry, MST validation, trusted DB resolver, and operational audit.

use crate::{
    error::ApiError,
    firm::{ClientRecord, ClientStatus, auth::AuthenticatedUser},
};
use actix_web::{HttpResponse, get, post, web};
use serde::Deserialize;
use sqlx::PgPool;

/// Validates a Vietnamese Tax Code (MST): 10 digits or 13 digits (with or without `-`).
pub fn normalize_mst(raw: &str) -> Result<String, ApiError> {
    let digits: String = raw.chars().filter(|c| *c != '-').collect();
    if (digits.len() == 10 || digits.len() == 13) && digits.chars().all(|c| c.is_ascii_digit()) {
        Ok(digits)
    } else {
        Err(ApiError::UnprocessableEntity(
            "company_id (MST) must be 10 or 13 digits".to_string(),
        ))
    }
}

/// Derives the deterministic PostgreSQL database name for a client MST.
pub fn client_database_name(mst: &str) -> String {
    format!("accounting_client_{mst}")
}

/// Resolves the trusted client database name from server-side metadata.
/// Rejects missing or `SUSPENDED` clients.
pub async fn resolve_client_db_name(pool: &PgPool, company_id: &str) -> Result<String, ApiError> {
    let row = sqlx::query_as::<_, (String, String)>(
        "SELECT status, database_name FROM client_companies WHERE company_id = $1",
    )
    .bind(company_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (status, database_name) =
        row.ok_or_else(|| ApiError::NotFound(format!("client {company_id} not found")))?;

    if status == "SUSPENDED" {
        return Err(ApiError::UnprocessableEntity(format!(
            "client {company_id} is suspended"
        )));
    }

    Ok(database_name)
}

/// Request payload to register a new client company in the Firm Control Plane.
#[derive(Debug, Deserialize)]
pub struct RegisterClientRequest {
    /// Vietnamese Tax Code (MST).
    pub company_id: String,
    /// Legal company name.
    pub legal_name: String,
}

/// Registers a new client company in `client_companies` and records an operational audit log.
#[post("/api/v1/firm/clients")]
pub async fn register_client(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    body: web::Json<RegisterClientRequest>,
) -> Result<HttpResponse, ApiError> {
    let mst = normalize_mst(&body.company_id)?;
    let legal_name = body.legal_name.trim();
    if legal_name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "legal_name must not be empty".to_string(),
        ));
    }
    let db_name = client_database_name(&mst);

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO client_companies (company_id, legal_name, status, database_name) VALUES ($1, $2, 'ONBOARDING', $3)",
    )
    .bind(&mst)
    .bind(legal_name)
    .bind(&db_name)
    .execute(&mut *tx)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("client {mst} is already registered"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, company_id, action) VALUES ($1, $2, 'REGISTER_CLIENT')",
    )
    .bind(user.user_id)
    .bind(&mst)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(ClientRecord {
        company_id: mst,
        legal_name: legal_name.to_string(),
        status: ClientStatus::Onboarding,
        database_name: db_name,
    }))
}

/// Lists all registered client companies in the Firm Control Plane.
#[get("/api/v1/firm/clients")]
pub async fn list_clients(
    pool: web::Data<PgPool>,
    _user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let rows = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT company_id, legal_name, status, database_name FROM client_companies ORDER BY company_id",
    )
    .fetch_all(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let clients: Vec<ClientRecord> = rows
        .into_iter()
        .map(|(company_id, legal_name, status, database_name)| {
            let parsed_status = match status.as_str() {
                "ACTIVE" => ClientStatus::Active,
                "SUSPENDED" => ClientStatus::Suspended,
                "ONBOARDING" => ClientStatus::Onboarding,
                other => {
                    tracing::warn!(company_id = %company_id, status = %other, "unknown client status");
                    ClientStatus::Onboarding
                }
            };
            ClientRecord {
                company_id,
                legal_name,
                status: parsed_status,
                database_name,
            }
        })
        .collect();

    Ok(HttpResponse::Ok().json(clients))
}

/// Switches the active client company for the current provider session.
/// Rejects `ONBOARDING`, `SUSPENDED`, or unknown clients.
#[post("/api/v1/firm/clients/{company_id}/switch")]
pub async fn switch_client(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    path: web::Path<String>,
) -> Result<HttpResponse, ApiError> {
    let mst = normalize_mst(&path.into_inner())?;
    let status = sqlx::query_scalar::<_, String>(
        "SELECT status FROM client_companies WHERE company_id = $1",
    )
    .bind(&mst)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("client {mst} not found")))?;

    if status != "ACTIVE" {
        return Err(ApiError::UnprocessableEntity(format!(
            "client {mst} is not active (status: {status})"
        )));
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("UPDATE provider_sessions SET active_company_id = $1 WHERE token = $2")
        .bind(&mst)
        .bind(&user.session_token)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, company_id, action) VALUES ($1, $2, 'SWITCH_CLIENT')",
    )
    .bind(user.user_id)
    .bind(&mst)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({ "active_company_id": mst })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mst_validation_accepts_10_and_13_digits() {
        assert_eq!(normalize_mst("0101234567").unwrap(), "0101234567");
        assert_eq!(normalize_mst("0101234567-001").unwrap(), "0101234567001");
        assert!(normalize_mst("123").is_err());
        assert!(normalize_mst("010123456A").is_err());
    }

    #[test]
    fn client_db_name_is_deterministic() {
        assert_eq!(
            client_database_name("0101234567"),
            "accounting_client_0101234567"
        );
    }
}
