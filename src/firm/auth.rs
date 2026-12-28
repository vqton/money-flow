//! Provider authentication (Argon2id) and HTTP-only session cookie extractor.

use crate::{config::AppConfig, error::ApiError};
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
use sqlx::PgPool;
use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{Mutex, OnceLock},
    time::{Duration as StdDuration, Instant},
};
use uuid::Uuid;

/// Name of the HTTP-only session cookie.
pub const SESSION_COOKIE_NAME: &str = "accounting_session";

const LOGIN_MAX_FAILURES: u32 = 5;
const LOGIN_WINDOW: StdDuration = StdDuration::from_secs(60);

static LOGIN_ATTEMPTS: OnceLock<Mutex<HashMap<String, (u32, Instant)>>> = OnceLock::new();

fn login_rate_limit_key(client_ip: &str, username: &str) -> String {
    format!("{client_ip}:{}", username.trim().to_ascii_lowercase())
}

fn check_login_rate_limit(client_ip: &str, username: &str) -> Result<(), ApiError> {
    let key = login_rate_limit_key(client_ip, username);
    let map = LOGIN_ATTEMPTS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = map
        .lock()
        .map_err(|_| ApiError::Internal("rate limit lock poisoned".to_string()))?;
    let now = Instant::now();
    if let Some((count, window_start)) = guard.get(&key) {
        if now.duration_since(*window_start) < LOGIN_WINDOW && *count >= LOGIN_MAX_FAILURES {
            return Err(ApiError::TooManyRequests(
                "too many failed login attempts; please wait 60 seconds".to_string(),
            ));
        }
        if now.duration_since(*window_start) >= LOGIN_WINDOW {
            guard.remove(&key);
        }
    }
    Ok(())
}

fn record_login_failure(client_ip: &str, username: &str) {
    let key = login_rate_limit_key(client_ip, username);
    let map = LOGIN_ATTEMPTS.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut guard) = map.lock() {
        let now = Instant::now();
        if guard.len() > 256 {
            guard.retain(|_, (_, ts)| now.duration_since(*ts) < LOGIN_WINDOW);
        }
        let entry = guard.entry(key).or_insert((0, now));
        if now.duration_since(entry.1) >= LOGIN_WINDOW {
            *entry = (1, now);
        } else {
            entry.0 = entry.0.saturating_add(1);
        }
    }
}

fn clear_login_failures(client_ip: &str, username: &str) {
    let key = login_rate_limit_key(client_ip, username);
    if let Some(map) = LOGIN_ATTEMPTS.get()
        && let Ok(mut guard) = map.lock()
    {
        guard.remove(&key);
    }
}

/// Fixed RBAC role for provider staff (`provider_users.role`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProviderRole {
    /// Full firm administrator (users, settings, provisioning, all accounting).
    Admin,
    /// Chief accountant (`Kế toán trưởng`: period close/reopen, void/adjust, all accounting).
    ChiefAccountant,
    /// Staff accountant (`Kế toán viên`: daily vouchers, trading, reports; no close/void/admin).
    Accountant,
}

impl ProviderRole {
    /// Parses a DB/API role string (defaults unknown/legacy values to `Accountant`).
    pub fn from_db(raw: &str) -> Self {
        match raw.trim().to_ascii_uppercase().as_str() {
            "ADMIN" => Self::Admin,
            "CHIEF_ACCOUNTANT" => Self::ChiefAccountant,
            _ => Self::Accountant,
        }
    }

    /// Parses a strict API role string.
    pub fn parse_strict(raw: &str) -> Result<Self, ApiError> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "ADMIN" => Ok(Self::Admin),
            "CHIEF_ACCOUNTANT" => Ok(Self::ChiefAccountant),
            "ACCOUNTANT" => Ok(Self::Accountant),
            _ => Err(ApiError::UnprocessableEntity(
                "role must be ADMIN, CHIEF_ACCOUNTANT, or ACCOUNTANT".to_string(),
            )),
        }
    }

    /// Database string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "ADMIN",
            Self::ChiefAccountant => "CHIEF_ACCOUNTANT",
            Self::Accountant => "ACCOUNTANT",
        }
    }
}

/// Requires `ADMIN` role (`403` otherwise).
pub fn require_admin(user: &AuthenticatedUser) -> Result<(), ApiError> {
    if user.role == ProviderRole::Admin {
        Ok(())
    } else {
        Err(ApiError::Forbidden(
            "ADMIN role required for this operation".to_string(),
        ))
    }
}

/// Requires `CHIEF_ACCOUNTANT` or `ADMIN` role (`403` otherwise).
pub fn require_chief_or_admin(user: &AuthenticatedUser) -> Result<(), ApiError> {
    if matches!(
        user.role,
        ProviderRole::Admin | ProviderRole::ChiefAccountant
    ) {
        Ok(())
    } else {
        Err(ApiError::Forbidden(
            "CHIEF_ACCOUNTANT or ADMIN role required for this operation".to_string(),
        ))
    }
}

/// Authenticated provider user extracted from a valid session cookie.
#[derive(Debug, Clone, Serialize)]
pub struct AuthenticatedUser {
    /// Internal provider user ID.
    pub user_id: i64,
    /// Login username.
    pub username: String,
    /// Display full name.
    pub full_name: String,
    /// Server-derived RBAC role.
    pub role: ProviderRole,
    /// Server-derived system admin flag (`role == ADMIN`).
    pub is_system_admin: bool,
    /// Currently selected client MST (`company_id`), if any.
    pub active_company_id: Option<String>,
    /// Optional expected client MST from `X-Client-Context` header (multi-tab guard).
    #[serde(skip_serializing)]
    pub expected_company_id: Option<String>,
    /// Session token (not serialized to JSON).
    #[serde(skip_serializing)]
    pub session_token: String,
}

impl FromRequest for AuthenticatedUser {
    type Error = ApiError;
    type Future = Pin<Box<dyn Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _payload: &mut Payload) -> Self::Future {
        let pool = req.app_data::<web::Data<PgPool>>().cloned();
        let token = req
            .cookie(SESSION_COOKIE_NAME)
            .map(|c| c.value().to_string());
        let expected_company_id = req
            .headers()
            .get("X-Client-Context")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        Box::pin(async move {
            let pool = pool.ok_or_else(|| ApiError::Internal("db pool missing".to_string()))?;
            let token =
                token.ok_or_else(|| ApiError::Unauthorized("missing session".to_string()))?;

            let row = sqlx::query_as::<_, (i64, String, String, String, Option<String>)>(
                "SELECT u.id, u.username, u.full_name, u.role, s.active_company_id
                 FROM provider_sessions s
                 JOIN provider_users u ON u.id = s.user_id
                 WHERE s.token = $1 AND s.expires_at > NOW() AND u.is_active = TRUE",
            )
            .bind(&token)
            .fetch_optional(pool.get_ref())
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

            let (user_id, username, full_name, role_str, active_company_id) = row
                .ok_or_else(|| ApiError::Unauthorized("invalid or expired session".to_string()))?;
            let role = ProviderRole::from_db(&role_str);

            Ok(AuthenticatedUser {
                user_id,
                username,
                full_name,
                role,
                is_system_admin: role == ProviderRole::Admin,
                active_company_id,
                expected_company_id,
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
    req: HttpRequest,
    pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    body: web::Json<LoginRequest>,
) -> Result<HttpResponse, ApiError> {
    let client_ip = req
        .peer_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|| "unknown".to_string());
    check_login_rate_limit(&client_ip, &body.username)?;

    let row = sqlx::query_as::<_, (i64, String, String, String, String, bool)>(
        "SELECT id, username, password_hash, full_name, role, is_active FROM provider_users WHERE username = $1",
    )
    .bind(&body.username)
    .fetch_optional(pool.get_ref())
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (user_id, username, password_hash, full_name, role_str, is_active) = match row {
        Some(r) => r,
        None => {
            record_login_failure(&client_ip, &body.username);
            return Err(ApiError::Unauthorized("invalid credentials".to_string()));
        }
    };
    let role = ProviderRole::from_db(&role_str);

    if !is_active || !verify_password(&body.password, &password_hash) {
        record_login_failure(&client_ip, &body.username);
        return Err(ApiError::Unauthorized("invalid credentials".to_string()));
    }

    clear_login_failures(&client_ip, &body.username);
    let token = generate_session_token();
    let expires_at = Utc::now() + Duration::hours(12);

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("INSERT INTO provider_sessions (token, user_id, expires_at) VALUES ($1, $2, $3)")
        .bind(&token)
        .bind(user_id)
        .bind(expires_at)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("INSERT INTO operational_audit_logs (actor_user_id, action) VALUES ($1, 'LOGIN')")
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
        .secure(cfg.cookie_secure)
        .same_site(SameSite::Lax)
        .max_age(actix_web::cookie::time::Duration::hours(12))
        .finish();

    Ok(HttpResponse::Ok().cookie(cookie).json(AuthenticatedUser {
        user_id,
        username,
        full_name,
        role,
        is_system_admin: role == ProviderRole::Admin,
        active_company_id: None,
        expected_company_id: None,
        session_token: token,
    }))
}

/// Logs out the current provider session and clears the session cookie.
#[post("/api/v1/auth/logout")]
pub async fn logout(
    pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    sqlx::query("DELETE FROM provider_sessions WHERE token = $1")
        .bind(&user.session_token)
        .execute(pool.get_ref())
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let cookie = Cookie::build(SESSION_COOKIE_NAME, "")
        .path("/")
        .http_only(true)
        .secure(cfg.cookie_secure)
        .same_site(SameSite::Lax)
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

    #[test]
    fn login_rate_limit_blocks_after_five_failures_and_resets() {
        let user = "rate_limit_test_user";
        clear_login_failures("127.0.0.1", user);
        for _ in 0..5 {
            assert!(check_login_rate_limit("127.0.0.1", user).is_ok());
            record_login_failure("127.0.0.1", user);
        }
        assert!(matches!(
            check_login_rate_limit("127.0.0.1", user),
            Err(ApiError::TooManyRequests(_))
        ));
        // Different IP is not locked out (prevents remote per-account DoS)
        assert!(check_login_rate_limit("10.0.0.2", user).is_ok());
        clear_login_failures("127.0.0.1", user);
        assert!(check_login_rate_limit("127.0.0.1", user).is_ok());
    }

    #[test]
    fn rbac_role_guards_enforce_boundaries() {
        let mk = |role: ProviderRole| AuthenticatedUser {
            user_id: 1,
            username: "u".to_string(),
            full_name: "U".to_string(),
            role,
            is_system_admin: role == ProviderRole::Admin,
            active_company_id: None,
            expected_company_id: None,
            session_token: "t".to_string(),
        };
        let admin = mk(ProviderRole::Admin);
        let chief = mk(ProviderRole::ChiefAccountant);
        let acct = mk(ProviderRole::Accountant);

        assert!(require_admin(&admin).is_ok());
        assert!(matches!(require_admin(&chief), Err(ApiError::Forbidden(_))));
        assert!(matches!(require_admin(&acct), Err(ApiError::Forbidden(_))));

        assert!(require_chief_or_admin(&admin).is_ok());
        assert!(require_chief_or_admin(&chief).is_ok());
        assert!(matches!(
            require_chief_or_admin(&acct),
            Err(ApiError::Forbidden(_))
        ));
    }
}
