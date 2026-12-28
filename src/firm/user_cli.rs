//! Control Plane User Management business logic for the `user_admin` CLI.

use crate::{
    error::ApiError,
    firm::auth::{ProviderRole, hash_password},
};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgPool;

/// Non-sensitive provider user summary for CLI listing (`password_hash` omitted).
#[derive(Debug, Clone, Serialize, sqlx::FromRow, PartialEq, Eq)]
pub struct CliUserRow {
    /// Internal user ID.
    pub id: i64,
    /// Login username.
    pub username: String,
    /// Display full name.
    pub full_name: String,
    /// RBAC role (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`).
    pub role: String,
    /// Active flag.
    pub is_active: bool,
    /// Account creation timestamp.
    pub created_at: DateTime<Utc>,
}

/// Normalizes and validates a CLI username (`1..=100` chars, lowercase).
pub fn normalize_username(raw: &str) -> Result<String, ApiError> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() || trimmed.len() > 100 || trimmed.chars().any(char::is_whitespace) {
        return Err(ApiError::UnprocessableEntity(
            "username must be 1..=100 non-whitespace characters".to_string(),
        ));
    }
    Ok(trimmed)
}

/// Validates minimum password length (`>= 8` characters).
pub fn validate_password_strength(password: &str) -> Result<(), ApiError> {
    if password.len() < 8 {
        return Err(ApiError::UnprocessableEntity(
            "password must be at least 8 characters".to_string(),
        ));
    }
    Ok(())
}

async fn ensure_not_last_active_admin(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    current_role: &str,
    current_active: bool,
    next_role: &str,
    next_active: bool,
) -> Result<(), ApiError> {
    if current_role == "ADMIN" && current_active && (next_role != "ADMIN" || !next_active) {
        let active_admins = sqlx::query_scalar::<_, i64>(
            "SELECT id FROM provider_users WHERE role = 'ADMIN' AND is_active = TRUE FOR UPDATE",
        )
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if active_admins.len() <= 1 {
            return Err(ApiError::UnprocessableEntity(
                "cannot demote or disable the last active ADMIN".to_string(),
            ));
        }
    }
    Ok(())
}

/// Creates a new provider user via CLI with Argon2id hashing and operational audit log.
pub async fn cli_create_user(
    pool: &PgPool,
    username: &str,
    full_name: &str,
    role_raw: &str,
    password: &str,
) -> Result<CliUserRow, ApiError> {
    let uname = normalize_username(username)?;
    let fname = full_name.trim();
    if fname.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "full_name must not be empty".to_string(),
        ));
    }
    let role = ProviderRole::parse_strict(role_raw)?;
    validate_password_strength(password)?;
    let pw_hash = hash_password(password)?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let row = match sqlx::query_as::<_, CliUserRow>(
        "INSERT INTO provider_users (username, password_hash, full_name, role, is_active)
         VALUES ($1, $2, $3, $4, TRUE)
         RETURNING id, username, full_name, role, is_active, created_at",
    )
    .bind(&uname)
    .bind(&pw_hash)
    .bind(fname)
    .bind(role.as_str())
    .fetch_one(&mut *tx)
    .await
    {
        Ok(r) => r,
        Err(sqlx::Error::Database(db)) if db.code().as_deref() == Some("23505") => {
            return Err(ApiError::UnprocessableEntity(format!(
                "username '{uname}' already exists"
            )));
        }
        Err(e) => return Err(ApiError::Internal(e.to_string())),
    };

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, action, details)
         VALUES (NULL, 'CLI_CREATE_USER', $1::jsonb)",
    )
    .bind(
        serde_json::json!({
            "target_username": row.username,
            "role": row.role,
            "source": "CLI"
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(row)
}

/// Lists all provider users without `password_hash`.
pub async fn cli_list_users(pool: &PgPool) -> Result<Vec<CliUserRow>, ApiError> {
    sqlx::query_as::<_, CliUserRow>(
        "SELECT id, username, full_name, role, is_active, created_at
         FROM provider_users ORDER BY id ASC",
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))
}

/// Updates a user's RBAC role and revokes active sessions (enforces last-ADMIN guard).
pub async fn cli_set_role(
    pool: &PgPool,
    username: &str,
    role_raw: &str,
) -> Result<CliUserRow, ApiError> {
    let uname = normalize_username(username)?;
    let next_role = ProviderRole::parse_strict(role_raw)?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (uid, cur_role, cur_active) = sqlx::query_as::<_, (i64, String, bool)>(
        "SELECT id, role, is_active FROM provider_users WHERE username = $1 FOR UPDATE",
    )
    .bind(&uname)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("user '{uname}' not found")))?;

    ensure_not_last_active_admin(
        &mut tx,
        &cur_role,
        cur_active,
        next_role.as_str(),
        cur_active,
    )
    .await?;

    let updated = sqlx::query_as::<_, CliUserRow>(
        "UPDATE provider_users SET role = $1 WHERE id = $2
         RETURNING id, username, full_name, role, is_active, created_at",
    )
    .bind(next_role.as_str())
    .bind(uid)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("DELETE FROM provider_sessions WHERE user_id = $1")
        .bind(uid)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, action, details)
         VALUES (NULL, 'CLI_SET_ROLE', $1::jsonb)",
    )
    .bind(
        serde_json::json!({
            "target_username": uname,
            "old_role": cur_role,
            "new_role": updated.role,
            "source": "CLI"
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(updated)
}

/// Enables or disables a user account (revokes sessions on disable; enforces last-ADMIN guard).
pub async fn cli_set_user_active(
    pool: &PgPool,
    username: &str,
    active: bool,
) -> Result<CliUserRow, ApiError> {
    let uname = normalize_username(username)?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (uid, cur_role, cur_active) = sqlx::query_as::<_, (i64, String, bool)>(
        "SELECT id, role, is_active FROM provider_users WHERE username = $1 FOR UPDATE",
    )
    .bind(&uname)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("user '{uname}' not found")))?;

    ensure_not_last_active_admin(&mut tx, &cur_role, cur_active, &cur_role, active).await?;

    let updated = sqlx::query_as::<_, CliUserRow>(
        "UPDATE provider_users SET is_active = $1 WHERE id = $2
         RETURNING id, username, full_name, role, is_active, created_at",
    )
    .bind(active)
    .bind(uid)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if !active {
        sqlx::query("DELETE FROM provider_sessions WHERE user_id = $1")
            .bind(uid)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    let action = if active {
        "CLI_ENABLE_USER"
    } else {
        "CLI_DISABLE_USER"
    };
    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, action, details)
         VALUES (NULL, $1, $2::jsonb)",
    )
    .bind(action)
    .bind(serde_json::json!({ "target_username": uname, "source": "CLI" }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(updated)
}

/// Resets a user's password via CLI and revokes all active sessions.
pub async fn cli_reset_password(
    pool: &PgPool,
    username: &str,
    new_password: &str,
) -> Result<(), ApiError> {
    let uname = normalize_username(username)?;
    validate_password_strength(new_password)?;
    let pw_hash = hash_password(new_password)?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let uid = sqlx::query_scalar::<_, i64>(
        "SELECT id FROM provider_users WHERE username = $1 FOR UPDATE",
    )
    .bind(&uname)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("user '{uname}' not found")))?;

    sqlx::query("UPDATE provider_users SET password_hash = $1 WHERE id = $2")
        .bind(&pw_hash)
        .bind(uid)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("DELETE FROM provider_sessions WHERE user_id = $1")
        .bind(uid)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, action, details)
         VALUES (NULL, 'CLI_RESET_PASSWORD', $1::jsonb)",
    )
    .bind(serde_json::json!({ "target_username": uname, "source": "CLI" }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(())
}

/// Revokes all active sessions for a provider user.
pub async fn cli_revoke_sessions(pool: &PgPool, username: &str) -> Result<u64, ApiError> {
    let uname = normalize_username(username)?;

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let uid = sqlx::query_scalar::<_, i64>("SELECT id FROM provider_users WHERE username = $1")
        .bind(&uname)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
        .ok_or_else(|| ApiError::NotFound(format!("user '{uname}' not found")))?;

    let res = sqlx::query("DELETE FROM provider_sessions WHERE user_id = $1")
        .bind(uid)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let revoked = res.rows_affected();

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, action, details)
         VALUES (NULL, 'CLI_REVOKE_SESSIONS', $1::jsonb)",
    )
    .bind(
        serde_json::json!({
            "target_username": uname,
            "revoked_count": revoked,
            "source": "CLI"
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(revoked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn username_and_password_validation_rules() {
        assert_eq!(normalize_username("  Admin_01 ").unwrap(), "admin_01");
        assert!(normalize_username("").is_err());
        assert!(normalize_username("has space").is_err());
        assert!(validate_password_strength("short").is_err());
        assert!(validate_password_strength("ValidPass1").is_ok());
    }

    #[test]
    fn cli_user_row_never_contains_password_hash() {
        let row = CliUserRow {
            id: 1,
            username: "admin".to_string(),
            full_name: "Admin".to_string(),
            role: "ADMIN".to_string(),
            is_active: true,
            created_at: Utc::now(),
        };
        let json = serde_json::to_string(&row).expect("json");
        assert!(!json.contains("password"));
        assert!(json.contains("ADMIN"));
    }
}
