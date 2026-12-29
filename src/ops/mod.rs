//! Documents, Production Hardening (DB health), and Readiness endpoints.

pub mod backup;

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64_STD};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const MAX_DOC_BYTES: usize = 10 * 1024 * 1024;

/// Computes lowercase hex SHA-256 digest of raw bytes.
pub fn compute_sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// Sanitizes an uploaded filename to a single safe basename (no path separators, quotes, or control chars).
pub fn sanitize_file_name(raw: &str) -> Result<String, ApiError> {
    let base = Path::new(raw.trim())
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .trim();
    let cleaned: String = base
        .chars()
        .filter(|c| !matches!(c, '"' | '\'' | ';' | '\\' | '/') && !c.is_control())
        .collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() || cleaned.len() > 255 || cleaned.contains("..") {
        return Err(ApiError::UnprocessableEntity(
            "invalid file_name".to_string(),
        ));
    }
    Ok(cleaned.to_string())
}

/// Normalizes allowed upload content types.
pub fn validate_content_type(raw: Option<&str>) -> Result<&'static str, ApiError> {
    match raw
        .unwrap_or("application/octet-stream")
        .trim()
        .to_ascii_lowercase()
        .as_str()
    {
        "application/pdf" => Ok("application/pdf"),
        "application/xml" | "text/xml" => Ok("application/xml"),
        "image/png" => Ok("image/png"),
        "image/jpeg" | "image/jpg" => Ok("image/jpeg"),
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
            Ok("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
        }
        "application/octet-stream" => Ok("application/octet-stream"),
        _ => Err(ApiError::UnprocessableEntity(
            "unsupported content_type; allowed: PDF, XML, PNG, JPEG, XLSX".to_string(),
        )),
    }
}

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
    /// MIME content type.
    pub content_type: Option<String>,
    /// Stored byte size.
    pub byte_size: Option<i64>,
    /// Whether a binary file is stored on disk.
    pub has_file: bool,
}

/// Request payload to upload a real document binary (<= 10 MiB decoded).
#[derive(Debug, Deserialize)]
pub struct UploadDocumentRequest {
    /// `INVOICE`, `RECEIPT`, `CONTRACT`, or `OTHER`.
    pub doc_type: String,
    /// Original file name.
    pub file_name: String,
    /// MIME content type.
    #[serde(default)]
    pub content_type: Option<String>,
    /// Base64-encoded file bytes.
    pub content_base64: String,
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
    control_pool: web::Data<PgPool>,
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
    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO documents (company_id, doc_type, file_name, sha256_hex, linked_voucher_id, uploaded_by)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(&client.company_id)
    .bind(doc_type)
    .bind(file_name)
    .bind(sha256)
    .bind(body.linked_voucher_id)
    .bind(user.user_id)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(DocumentDto {
        id,
        doc_type: doc_type.to_string(),
        file_name: file_name.to_string(),
        sha256_hex: sha256.to_string(),
        linked_voucher_id: body.linked_voucher_id,
        content_type: None,
        byte_size: None,
        has_file: false,
    }))
}

/// Uploads a binary document (<= 10 MiB), computes SHA-256, stores tenant-isolated on disk.
#[post("/api/v1/documents/upload")]
pub async fn upload_document(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<UploadDocumentRequest>,
) -> Result<HttpResponse, ApiError> {
    let doc_type = validate_doc_type(&body.doc_type)?;
    let file_name = sanitize_file_name(&body.file_name)?;
    let content_type = validate_content_type(body.content_type.as_deref())?;
    let bytes = BASE64_STD
        .decode(body.content_base64.trim())
        .map_err(|_| ApiError::UnprocessableEntity("invalid base64 content".to_string()))?;
    if bytes.is_empty() || bytes.len() > MAX_DOC_BYTES {
        return Err(ApiError::UnprocessableEntity(
            "file size must be 1 byte..=10 MiB".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    if let Some(vid) = body.linked_voucher_id {
        let exists: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM vouchers WHERE id = $1 AND company_id = $2")
                .bind(vid)
                .bind(&client.company_id)
                .fetch_one(&client.pool)
                .await
                .map_err(|e| ApiError::Internal(e.to_string()))?;
        if exists == 0 {
            return Err(ApiError::UnprocessableEntity(format!(
                "linked_voucher_id {vid} not found in active client"
            )));
        }
    }
    let sha256_hex = compute_sha256_hex(&bytes);
    let storage_key = format!("{}/{}", client.company_id, Uuid::new_v4());
    let disk_path = PathBuf::from(&cfg.document_storage_dir).join(&storage_key);
    if let Some(parent) = disk_path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
    }
    tokio::fs::write(&disk_path, &bytes)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let byte_size = bytes.len() as i64;
    let db_res: Result<i64, ApiError> = async {
        let mut tx = client
            .pool
            .begin()
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

        let id = sqlx::query_scalar::<_, i64>(
            "INSERT INTO documents (company_id, doc_type, file_name, sha256_hex, linked_voucher_id, uploaded_by, storage_key, content_type, byte_size)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id",
        )
        .bind(&client.company_id)
        .bind(doc_type)
        .bind(&file_name)
        .bind(&sha256_hex)
        .bind(body.linked_voucher_id)
        .bind(user.user_id)
        .bind(&storage_key)
        .bind(content_type)
        .bind(byte_size)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        sqlx::query(
            "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
             VALUES ($1, $2, 'UPLOAD_DOCUMENT', 'document', $3, $4::jsonb)",
        )
        .bind(&client.company_id)
        .bind(user.user_id)
        .bind(id.to_string())
        .bind(serde_json::json!({ "file_name": file_name, "byte_size": byte_size, "sha256": sha256_hex }).to_string())
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        tx.commit()
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        Ok(id)
    }
    .await;

    let id = match db_res {
        Ok(id) => id,
        Err(e) => {
            let _ = tokio::fs::remove_file(&disk_path).await;
            return Err(e);
        }
    };

    Ok(HttpResponse::Created().json(DocumentDto {
        id,
        doc_type: doc_type.to_string(),
        file_name,
        sha256_hex,
        linked_voucher_id: body.linked_voucher_id,
        content_type: Some(content_type.to_string()),
        byte_size: Some(byte_size),
        has_file: true,
    }))
}

/// Downloads a stored document binary scoped strictly to the active client (`404` across tenants).
#[get("/api/v1/documents/{id}/download")]
pub async fn download_document(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
) -> Result<HttpResponse, ApiError> {
    let doc_id = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let row = sqlx::query_as::<_, (String, Option<String>, Option<String>)>(
        "SELECT file_name, storage_key, content_type
         FROM documents
         WHERE id = $1 AND company_id = $2",
    )
    .bind(doc_id)
    .bind(&client.company_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("document {doc_id} not found")))?;

    let (file_name, storage_key, content_type) = row;
    let key = storage_key
        .ok_or_else(|| ApiError::NotFound("document has no stored binary file".to_string()))?;
    let disk_path = PathBuf::from(&cfg.document_storage_dir).join(&key);
    let bytes = tokio::fs::read(&disk_path)
        .await
        .map_err(|_| ApiError::NotFound("document binary missing on storage".to_string()))?;

    let safe_name = sanitize_file_name(&file_name).unwrap_or_else(|_| "document".to_string());
    Ok(HttpResponse::Ok()
        .content_type(
            content_type
                .as_deref()
                .unwrap_or("application/octet-stream"),
        )
        .insert_header(("X-Content-Type-Options", "nosniff"))
        .insert_header((
            "Content-Disposition",
            format!("attachment; filename=\"{safe_name}\""),
        ))
        .body(bytes))
}

/// Lists documents for the active client.
#[get("/api/v1/documents")]
pub async fn list_documents(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, String, Option<i64>, Option<String>, Option<i64>, Option<String>)>(
        "SELECT id, doc_type, file_name, sha256_hex, linked_voucher_id, content_type, byte_size, storage_key
         FROM documents WHERE company_id = $1 ORDER BY id DESC LIMIT 100",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<DocumentDto> = rows
        .into_iter()
        .map(
            |(
                id,
                doc_type,
                file_name,
                sha256_hex,
                linked_voucher_id,
                content_type,
                byte_size,
                storage_key,
            )| {
                DocumentDto {
                    id,
                    doc_type,
                    file_name,
                    sha256_hex,
                    linked_voucher_id,
                    content_type,
                    byte_size,
                    has_file: storage_key.is_some(),
                }
            },
        )
        .collect();
    Ok(HttpResponse::Ok().json(items))
}

/// Audit log entry DTO returned by `GET /api/v1/ops/audit-logs`.
#[derive(Debug, Serialize)]
pub struct AuditLogEntryDto {
    /// Audit log ID.
    pub id: i64,
    /// Actor user ID.
    pub actor_user_id: i64,
    /// Actor username resolved from Control Plane.
    pub actor_username: String,
    /// Action code (e.g. `POST_VOUCHER`).
    pub action: String,
    /// Entity type (e.g. `voucher`).
    pub entity_type: String,
    /// Entity ID.
    pub entity_id: String,
    /// Optional JSON details.
    pub details: Option<serde_json::Value>,
    /// Server-assigned timestamp.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Query parameters for `GET /api/v1/ops/audit-logs`.
#[derive(Debug, Deserialize)]
pub struct ListAuditLogsQuery {
    /// Optional search string matching actor username, action, entity_type, or entity_id.
    #[serde(default)]
    pub search: Option<String>,
    /// Maximum rows (`1..=500`, default `100`).
    #[serde(default)]
    pub limit: Option<i64>,
}

/// Lists recorded client-plane `audit_logs` entries for the active company.
#[get("/api/v1/ops/audit-logs")]
pub async fn list_audit_logs(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<ListAuditLogsQuery>,
) -> Result<HttpResponse, ApiError> {
    let limit = query.limit.unwrap_or(100).clamp(1, 500);
    let search = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase);

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let search_pattern = search.as_ref().map(|q| format!("%{q}%"));
    let matched_actor_ids: Vec<i64> = if let Some(ref pat) = search_pattern {
        sqlx::query_scalar::<_, i64>("SELECT id FROM provider_users WHERE LOWER(username) LIKE $1")
            .bind(pat)
            .fetch_all(control_pool.get_ref())
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
    } else {
        Vec::new()
    };

    let rows = sqlx::query_as::<
        _,
        (
            i64,
            i64,
            String,
            String,
            String,
            Option<serde_json::Value>,
            chrono::DateTime<chrono::Utc>,
        ),
    >(
        "SELECT id, actor_user_id, action, entity_type, entity_id, details, created_at
         FROM audit_logs
         WHERE company_id = $1
           AND ($2::text IS NULL
                OR LOWER(action) LIKE $2
                OR LOWER(entity_type) LIKE $2
                OR LOWER(entity_id) LIKE $2
                OR actor_user_id = ANY($3))
         ORDER BY id DESC
         LIMIT $4",
    )
    .bind(&client.company_id)
    .bind(search_pattern.as_deref())
    .bind(&matched_actor_ids)
    .bind(limit)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut actor_ids: Vec<i64> = rows.iter().map(|r| r.1).collect();
    actor_ids.sort_unstable();
    actor_ids.dedup();

    let actor_rows = if actor_ids.is_empty() {
        Vec::new()
    } else {
        sqlx::query_as::<_, (i64, String)>(
            "SELECT id, username FROM provider_users WHERE id = ANY($1)",
        )
        .bind(&actor_ids)
        .fetch_all(control_pool.get_ref())
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
    };
    let actor_map: std::collections::HashMap<i64, String> = actor_rows.into_iter().collect();

    let items: Vec<AuditLogEntryDto> = rows
        .into_iter()
        .map(
            |(id, actor_user_id, action, entity_type, entity_id, details, created_at)| {
                let actor_username = actor_map
                    .get(&actor_user_id)
                    .cloned()
                    .unwrap_or_else(|| format!("user#{actor_user_id}"));
                AuditLogEntryDto {
                    id,
                    actor_user_id,
                    actor_username,
                    action,
                    entity_type,
                    entity_id,
                    details,
                    created_at,
                }
            },
        )
        .filter(|entry| match &search {
            None => true,
            Some(q) => {
                entry.actor_username.to_lowercase().contains(q)
                    || entry.action.to_lowercase().contains(q)
                    || entry.entity_type.to_lowercase().contains(q)
                    || entry.entity_id.to_lowercase().contains(q)
            }
        })
        .collect();

    Ok(HttpResponse::Ok().json(items))
}

/// Checks Firm Control DB (and active client DB if selected) connectivity.
#[get("/api/v1/ops/db-health")]
pub async fn db_health(
    control_pool: web::Data<PgPool>,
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
pub async fn readiness(control_pool: web::Data<PgPool>) -> Result<HttpResponse, ApiError> {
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

    #[test]
    fn document_sanitization_and_sha256_work() {
        assert_eq!(sanitize_file_name("../../etc/passwd").unwrap(), "passwd");
        assert_eq!(
            sanitize_file_name("bad\";name\r\n.pdf").unwrap(),
            "badname.pdf"
        );
        assert!(sanitize_file_name("   ").is_err());
        assert_eq!(
            compute_sha256_hex(b"hello"),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert!(validate_content_type(Some("application/pdf")).is_ok());
        assert!(validate_content_type(Some("application/x-msdownload")).is_err());
    }
}
