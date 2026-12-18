//! Provider authentication (Argon2id) and HTTP-only session cookie extractor.

use crate::error::ApiError;
use actix_web::{
    FromRequest, HttpRequest, HttpResponse,
    cookie::{Cookie, SameSite},
    dev::Payload,
    get, post, web,
};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;
use std::{future::Future, pin::Pin};
use uuid::Uuid;

/// Name of the HTTP-only session cookie.
pub const SESSION_COOKIE_NAME: &str = "accounting_session";

/// Authenticated provider user extracted from a valid session cookie.
#[derive(Debug, Clone, Serialize)]
pub struct AuthenticatedUser {
    /// Internal provider user ID.
    pub user_id: i64,
    /// Login username.
    pub username: String,
    /// Display full name.
    pub full_name: String,
    /// Currently selected client MST (`company_id`), if any.
    pub active_company_id: Option<String>,
    /// Session token (not serialized to JSON).
    #[serde(skip_serializing)]
    pub session_token: String,
}

impl FromRequest for AuthenticatedUser {
    type Error = ApiError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let pool = req.app_data::<web::Data<MySqlPool>>().cloned();
        let token = req
            .cookie(SESSION_COOKIE_NAME)
            .map(|c| c.value().to_string());

        Box::pin(async move {
            let pool = pool.ok_or_else(|| ApiError::Internal("db pool missing".to_string()))?;
            let token =
                token.ok_or_else(|| ApiError::Unauthorized("missing session".to_string()))?;

            let row = sqlx::query_as::<_, (i64, String, String, Option<String>)>(
                "SELECT u.id, u.username, u.full_name, s.active_company_id
                 FROM provider_sessions s
                 JOIN provider_users u ON u.id = s.user_id
                 WHERE s.token = ? AND s.expires_at > UTC_TIMESTAMP() AND u.is_active = TRUE",
            )
            .bind(&token)
            .fetch_optional(pool.get_ref())
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

            let (user_id, username, full_name, active_company_id) = row
                .ok_or_else(|| ApiError::Unauthorized("invalid or expired session".to_string()))?;

            Ok(AuthenticatedUser {
                user_id,
                username,
                full_name,
                active_company_id,
                session_token: token,
            })
        })
    }
}

/// Hashes a plaintext password using Argon2id.
pub fn hash_password(password: &str) -> Result<String, ApiError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| ApiError::Internal(e.to_string()))
}

/// Verifies a plaintext password against an Argon2id PHC hash.
pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// Generates a random 64-char hex-like session token from two UUIDv4s.
pub fn generate_session_token() -> String {
    format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple())
}

/// Login request payload.
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// Provider username.
    pub username: String,
    /// Plaintext password.
    pub password: String,
}

/// Authenticates a provider user and sets an HTTP-only session cookie.
#[post("/api/v1/auth/login")]
pub async fn login(
    pool: web::Data<MySqlPool>,
    body: web::Json<LoginRequest>,
) -> Result<HttpResponse, ApiError> {
    let row = sqlx::query_as::<_, (i64, String, String, String, bool)>(
        "SELECT id, username, password_hash, full_name, is_active FROM provider_users WHERE username = ?",
    )
    .bind(&body.username)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (user_id, username, password_hash, full_name, is_active) =
        row.ok_or_else(|| ApiError::Unauthorized("invalid credentials".to_string()))?;

    if !is_active || !verify_password(&body.password, &password_hash) {
        return Err(ApiError::Unauthorized("invalid credentials".to_string()));
    }

    let token = generate_session_token();
    let expires_at = (Utc::now() + Duration::hours(12)).naive_utc();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("INSERT INTO provider_sessions (token, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(&token)
        .bind(user_id)
        .bind(expires_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("INSERT INTO operational_audit_logs (actor_user_id, action) VALUES (?, 'LOGIN')")
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let cookie = Cookie::build(SESSION_COOKIE_NAME, token.clone())
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(actix_web::cookie::time::Duration::hours(12))
        .finish();

    Ok(HttpResponse::Ok().cookie(cookie).json(AuthenticatedUser {
        user_id,
        username,
        full_name,
        active_company_id: None,
        session_token: token,
    }))
}

/// Logs out the current provider session and clears the session cookie.
#[post("/api/v1/auth/logout")]
pub async fn logout(
    pool: web::Data<MySqlPool>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    sqlx::query("DELETE FROM provider_sessions WHERE token = ?")
        .bind(&user.session_token)
        .execute(pool.get_ref())
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let cookie = Cookie::build(SESSION_COOKIE_NAME, "")
        .path("/")
        .http_only(true)
        .max_age(actix_web::cookie::time::Duration::ZERO)
        .finish();

    Ok(HttpResponse::NoContent().cookie(cookie).finish())
}

/// Returns the currently authenticated provider user and active client context.
#[get("/api/v1/auth/me")]
pub async fn me(user: AuthenticatedUser) -> HttpResponse {
    HttpResponse::Ok().json(user)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argon2_hash_and_verify_roundtrip() {
        let hash = hash_password("correct-horse-battery-staple").expect("hash");
        assert!(verify_password("correct-horse-battery-staple", &hash));
        assert!(!verify_password("wrong-password", &hash));
    }

    #[test]
    fn session_token_has_64_hex_chars() {
        let token = generate_session_token();
        assert_eq!(token.len(), 64);
        assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
