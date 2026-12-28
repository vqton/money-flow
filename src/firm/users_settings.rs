//! Firm User Management (RBAC) & Persistent Firm Settings endpoints.

use crate::{
    error::ApiError,
    firm::auth::{AuthenticatedUser, ProviderRole, hash_password, require_admin},
};
use actix_web::{HttpResponse, get, patch, post, put, web};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Provider user summary DTO (never includes `password_hash`).
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ProviderUserDto {
    /// Internal user ID.
    pub id: i64,
    /// Login username.
    pub username: String,
    /// Full name.
    pub full_name: String,
    /// Role (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`).
    pub role: String,
    /// Active flag.
    pub is_active: bool,
}

/// Request payload to create a provider staff user.
#[derive(Debug, Deserialize)]
pub struct CreateProviderUserRequest {
    /// Unique username.
    pub username: String,
    /// Initial password (min 8 chars).
    pub password: String,
    /// Full name.
    pub full_name: String,
    /// Role (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`).
    pub role: String,
}

/// Request payload to update a provider user's role or active flag.
#[derive(Debug, Deserialize)]
pub struct UpdateProviderUserRequest {
    /// Optional new role.
    #[serde(default)]
    pub role: Option<String>,
    /// Optional new active flag.
    #[serde(default)]
    pub is_active: Option<bool>,
}

/// Persistent firm settings DTO.
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct FirmSettingsDto {
    /// Accounting firm display name.
    pub firm_name: String,
    /// Backup directory path.
    pub backup_dir: String,
    /// Default statutory regime (`TT99_2025` or `TT133_2016`).
    pub default_regime: String,
}

/// Lists all provider users (`ADMIN` only).
#[get("/api/v1/firm/users")]
pub async fn list_firm_users(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    require_admin(&user)?;
    let rows = sqlx::query_as::<_, ProviderUserDto>(
        "SELECT id, username, full_name, role, is_active FROM provider_users ORDER BY id ASC",
    )
    .fetch_all(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(HttpResponse::Ok().json(rows))
}

/// Creates a provider staff user (`ADMIN` only).
#[post("/api/v1/firm/users")]
pub async fn create_firm_user(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    body: web::Json<CreateProviderUserRequest>,
) -> Result<HttpResponse, ApiError> {
    require_admin(&user)?;
    let username = body.username.trim().to_ascii_lowercase();
    let full_name = body.full_name.trim();
    if username.is_empty() || full_name.is_empty() || body.password.len() < 8 {
        return Err(ApiError::UnprocessableEntity(
            "username, full_name required and password must be >= 8 chars".to_string(),
        ));
    }
    let role = ProviderRole::parse_strict(&body.role)?;
    let pw_hash = hash_password(&body.password)?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let created = match sqlx::query_as::<_, ProviderUserDto>(
        "INSERT INTO provider_users (username, password_hash, full_name, role)
         VALUES ($1, $2, $3, $4)
         RETURNING id, username, full_name, role, is_active",
    )
    .bind(&username)
    .bind(&pw_hash)
    .bind(full_name)
    .bind(role.as_str())
    .fetch_one(&mut *tx)
    .await
    {
        Ok(r) => r,
        Err(sqlx::Error::Database(db)) if db.code().as_deref() == Some("23505") => {
            return Err(ApiError::UnprocessableEntity(format!(
                "username '{username}' already exists"
            )));
        }
        Err(e) => return Err(ApiError::Internal(e.to_string())),
    };

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, action, details)
         VALUES ($1, 'CREATE_USER', $2::jsonb)",
    )
    .bind(user.user_id)
    .bind(serde_json::json!({ "target_user_id": created.id, "role": created.role }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(created))
}

/// Updates a provider user's role or active status (`ADMIN` only; prevents disabling last active ADMIN).
#[patch("/api/v1/firm/users/{id}")]
pub async fn update_firm_user(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<UpdateProviderUserRequest>,
) -> Result<HttpResponse, ApiError> {
    require_admin(&user)?;
    let target_id = path.into_inner();
    let new_role = body
        .role
        .as_deref()
        .map(ProviderRole::parse_strict)
        .transpose()?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let existing = sqlx::query_as::<_, (String, bool)>(
        "SELECT role, is_active FROM provider_users WHERE id = $1 FOR UPDATE",
    )
    .bind(target_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("user {target_id} not found")))?;

    let final_role = new_role.map(|r| r.as_str()).unwrap_or(&existing.0);
    let final_active = body.is_active.unwrap_or(existing.1);

    if existing.0 == "ADMIN" && existing.1 && (final_role != "ADMIN" || !final_active) {
        let active_admins = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM provider_users WHERE role = 'ADMIN' AND is_active = TRUE FOR UPDATE",
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if active_admins.len() <= 1 {
            return Err(ApiError::UnprocessableEntity(
                "cannot demote or disable the last active ADMIN".to_string(),
            ));
        }
    }

    let updated = sqlx::query_as::<_, ProviderUserDto>(
        "UPDATE provider_users SET role = $1, is_active = $2 WHERE id = $3
         RETURNING id, username, full_name, role, is_active",
    )
    .bind(final_role)
    .bind(final_active)
    .bind(target_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, action, details)
         VALUES ($1, 'UPDATE_USER', $2::jsonb)",
    )
    .bind(user.user_id)
    .bind(
        serde_json::json!({
            "target_user_id": target_id,
            "role": updated.role,
            "is_active": updated.is_active
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(updated))
}

/// Returns persistent firm settings.
#[get("/api/v1/firm/settings")]
pub async fn get_firm_settings(
    pool: web::Data<PgPool>,
    _user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let row = sqlx::query_as::<_, FirmSettingsDto>(
        "SELECT firm_name, backup_dir, default_regime FROM firm_settings WHERE id = 1",
    )
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(HttpResponse::Ok().json(row))
}

/// Updates persistent firm settings (`ADMIN` only).
#[put("/api/v1/firm/settings")]
pub async fn update_firm_settings(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    body: web::Json<FirmSettingsDto>,
) -> Result<HttpResponse, ApiError> {
    require_admin(&user)?;
    let firm_name = body.firm_name.trim();
    let backup_dir = body.backup_dir.trim();
    let regime = body.default_regime.trim();
    if firm_name.is_empty() || (regime != "TT99_2025" && regime != "TT133_2016") {
        return Err(ApiError::UnprocessableEntity(
            "firm_name required and default_regime must be TT99_2025 or TT133_2016".to_string(),
        ));
    }

    let updated = sqlx::query_as::<_, FirmSettingsDto>(
        "INSERT INTO firm_settings (id, firm_name, backup_dir, default_regime, updated_at)
         VALUES (1, $1, $2, $3, NOW())
         ON CONFLICT (id) DO UPDATE SET
           firm_name = EXCLUDED.firm_name,
           backup_dir = EXCLUDED.backup_dir,
           default_regime = EXCLUDED.default_regime,
           updated_at = NOW()
         RETURNING firm_name, backup_dir, default_regime",
    )
    .bind(firm_name)
    .bind(backup_dir)
    .bind(regime)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, action, details)
         VALUES ($1, 'UPDATE_FIRM_SETTINGS', $2::jsonb)",
    )
    .bind(user.user_id)
    .bind(serde_json::to_string(&updated).unwrap_or_default())
    .execute(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(updated))
}
