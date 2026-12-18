//! Documents, Production Hardening (DB health), and Readiness endpoints.

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

/// Validates document type (`INVOICE`, `RECEIPT`, `CONTRACT`, `OTHER`).
pub fn validate_doc_type(raw: &str) -> Result<&str, ApiError> {
    match raw {
        "INVOICE" | "RECEIPT" | "CONTRACT" | "OTHER" => Ok(raw),
        _ => Err(ApiError::UnprocessableEntity(
            "doc_type must be INVOICE, RECEIPT, CONTRACT, or OTHER".to_string(),
        )),
    }
}

/// Validates a 64-character lowercase/uppercase hex SHA-256 digest.
pub fn validate_sha256_hex(raw: &str) -> Result<&str, ApiError> {
    if raw.len() == 64 && raw.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(raw)
    } else {
        Err(ApiError::UnprocessableEntity(
            "sha256_hex must be 64 hex characters".to_string(),
        ))
    }
}

/// Document metadata DTO.
#[derive(Debug, Serialize)]
pub struct DocumentDto {
    /// Internal document ID.
    pub id: i64,
    /// Document type.
    pub doc_type: String,
    /// Original file name.
    pub file_name: String,
    /// SHA-256 hex digest.
    pub sha256_hex: String,
    /// Optional linked voucher ID.
    pub linked_voucher_id: Option<i64>,
}

/// Request payload to register document metadata.
#[derive(Debug, Deserialize)]
pub struct RegisterDocumentRequest {
    /// `INVOICE`, `RECEIPT`, `CONTRACT`, or `OTHER`.
    pub doc_type: String,
    /// File name.
    pub file_name: String,
    /// 64-char SHA-256 hex digest.
    pub sha256_hex: String,
    /// Optional linked voucher ID.
    pub linked_voucher_id: Option<i64>,
}

/// Registers document metadata for the active client.
#[post("/api/v1/documents")]
pub async fn register_document(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<RegisterDocumentRequest>,
) -> Result<HttpResponse, ApiError> {
    let doc_type = validate_doc_type(&body.doc_type)?;
    let sha256 = validate_sha256_hex(body.sha256_hex.trim())?;
    let file_name = body.file_name.trim();
    if file_name.is_empty() || file_name.len() > 255 {
        return Err(ApiError::UnprocessableEntity(
            "file_name must be 1..=255 bytes".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let res = sqlx::query(
        "INSERT INTO documents (company_id, doc_type, file_name, sha256_hex, linked_voucher_id, uploaded_by)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&client.company_id)
    .bind(doc_type)
    .bind(file_name)
    .bind(sha256)
    .bind(body.linked_voucher_id)
    .bind(user.user_id)
    .execute(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(DocumentDto {
        id: res.last_insert_id() as i64,
        doc_type: doc_type.to_string(),
        file_name: file_name.to_string(),
        sha256_hex: sha256.to_string(),
        linked_voucher_id: body.linked_voucher_id,
    }))
}

/// Lists documents for the active client.
#[get("/api/v1/documents")]
pub async fn list_documents(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, String, Option<i64>)>(
        "SELECT id, doc_type, file_name, sha256_hex, linked_voucher_id
         FROM documents WHERE company_id = ? ORDER BY id DESC LIMIT 100",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<DocumentDto> = rows
        .into_iter()
        .map(
            |(id, doc_type, file_name, sha256_hex, linked_voucher_id)| DocumentDto {
                id,
                doc_type,
                file_name,
                sha256_hex,
                linked_voucher_id,
            },
        )
        .collect();
    Ok(HttpResponse::Ok().json(items))
}

/// Checks Firm Control DB (and active client DB if selected) connectivity.
#[get("/api/v1/ops/db-health")]
pub async fn db_health(
    control_pool: web::Data<MySqlPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(control_pool.get_ref())
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let client_ok = if user.active_company_id.is_some() {
        let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
        sqlx::query_scalar::<_, i32>("SELECT 1")
            .fetch_one(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        Some(client.company_id)
    } else {
        None
    };

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "control_db": "ok",
        "active_client_db": client_ok
    })))
}

/// Returns operational readiness status for on-premises deployment.
#[get("/api/v1/ops/readiness")]
pub async fn readiness(control_pool: web::Data<MySqlPool>) -> Result<HttpResponse, ApiError> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(control_pool.get_ref())
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "ready": true,
        "service": "accounting"
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_type_validation() {
        assert_eq!(validate_doc_type("INVOICE").unwrap(), "INVOICE");
        assert_eq!(validate_doc_type("CONTRACT").unwrap(), "CONTRACT");
        assert!(validate_doc_type("EXE").is_err());
    }

    #[test]
    fn sha256_hex_validation() {
        assert!(validate_sha256_hex(&"a".repeat(64)).is_ok());
        assert!(validate_sha256_hex("abc").is_err());
        assert!(validate_sha256_hex(&"z".repeat(64)).is_err());
    }
}
