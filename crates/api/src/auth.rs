//! Server-derived session extractors, RBAC guards, and auth/admin endpoints (`SPEC-FND-002`).

use std::sync::Arc;

use axum::Json;
use axum::extract::{FromRequestParts, State};
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use domain::UserId;
use serde::{Deserialize, Serialize};

use crate::ApiError;

/// Verified server-side session context (`ADR-0003`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionContext {
    /// Session UUID.
    pub session_id: String,
    /// Authenticated user UUID.
    pub user_id: UserId,
    /// Whether this user is a `SystemAdmin`.
    pub is_system_admin: bool,
}

/// Port trait implemented by the server's session/auth store (`registry.db`).
pub trait AuthBackend: Send + Sync {
    /// Verifies credentials and returns `(token, user_id, expires_at)`.
    fn login(&self, username: &str, password: &str) -> Result<(String, UserId, String), ApiError>;

    /// Resolves an active session from a raw bearer token.
    fn resolve_session(&self, token: &str) -> Result<SessionContext, ApiError>;

    /// Revokes an active session by `session_id`.
    fn revoke_session(&self, session_id: &str) -> Result<(), ApiError>;

    /// Creates a new user (`SystemAdmin` only).
    fn create_user(
        &self,
        username: &str,
        password: &str,
        is_system_admin: bool,
    ) -> Result<UserId, ApiError>;

    /// Assigns a user's role for a tenant `company_id` (`SystemAdmin` only).
    fn assign_company(&self, user_id: UserId, company_id: &str, role: &str)
    -> Result<(), ApiError>;
}

/// Extractor requiring a valid `Authorization: Bearer <token>` session.
#[derive(Debug, Clone)]
pub struct RequireSession(pub SessionContext);

impl FromRequestParts<Arc<dyn AuthBackend>> for RequireSession {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<dyn AuthBackend>,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| ApiError::unauthorized("missing authorization header"))?;
        let token = header
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| ApiError::unauthorized("invalid bearer token"))?;
        let ctx = state.resolve_session(token)?;
        Ok(Self(ctx))
    }
}

/// Extractor requiring an authenticated `SystemAdmin` session.
#[derive(Debug, Clone)]
pub struct RequireSystemAdmin(pub SessionContext);

impl FromRequestParts<Arc<dyn AuthBackend>> for RequireSystemAdmin {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<dyn AuthBackend>,
    ) -> Result<Self, Self::Rejection> {
        let RequireSession(ctx) = RequireSession::from_request_parts(parts, state).await?;
        if !ctx.is_system_admin {
            return Err(ApiError::forbidden("system admin role required"));
        }
        Ok(Self(ctx))
    }
}

/// `POST /api/v1/auth/login` request payload.
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// Login username.
    pub username: String,
    /// Raw password.
    pub password: String,
}

/// `POST /api/v1/auth/login` response payload.
#[derive(Debug, Serialize)]
pub struct LoginResponse {
    /// Opaque bearer token.
    pub token: String,
    /// Authenticated user UUID.
    pub user_id: UserId,
    /// Session expiration RFC-3339 timestamp.
    pub expires_at: String,
}

/// `GET /api/v1/auth/me` response payload.
#[derive(Debug, Serialize)]
pub struct MeResponse {
    /// Authenticated user UUID.
    pub user_id: UserId,
    /// Active session UUID.
    pub session_id: String,
    /// Whether the user is a `SystemAdmin`.
    pub is_system_admin: bool,
}

/// `POST /api/v1/admin/users` request payload.
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    /// Unique username.
    pub username: String,
    /// Raw password.
    pub password: String,
    /// Whether to grant `SystemAdmin`.
    pub is_system_admin: bool,
}

/// `POST /api/v1/admin/users` response payload.
#[derive(Debug, Serialize)]
pub struct CreateUserResponse {
    /// Created user UUID.
    pub user_id: UserId,
}

/// `POST /api/v1/admin/assignments` request payload.
#[derive(Debug, Deserialize)]
pub struct AssignCompanyRequest {
    /// Target user UUID.
    pub user_id: UserId,
    /// Target tenant `company_id`.
    pub company_id: String,
    /// Assigned RBAC role name.
    pub role: String,
}

/// `POST /api/v1/auth/login` handler.
pub async fn login(
    State(auth): State<Arc<dyn AuthBackend>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let (token, user_id, expires_at) = auth.login(&req.username, &req.password)?;
    Ok(Json(LoginResponse {
        token,
        user_id,
        expires_at,
    }))
}

/// `POST /api/v1/auth/logout` handler.
pub async fn logout(
    State(auth): State<Arc<dyn AuthBackend>>,
    RequireSession(ctx): RequireSession,
) -> Result<StatusCode, ApiError> {
    auth.revoke_session(&ctx.session_id)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/auth/me` handler.
pub async fn me(RequireSession(ctx): RequireSession) -> Json<MeResponse> {
    Json(MeResponse {
        user_id: ctx.user_id,
        session_id: ctx.session_id,
        is_system_admin: ctx.is_system_admin,
    })
}

/// `POST /api/v1/admin/users` handler (`SystemAdmin` only).
pub async fn create_user(
    State(auth): State<Arc<dyn AuthBackend>>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    Json(req): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<CreateUserResponse>), ApiError> {
    let user_id = auth.create_user(&req.username, &req.password, req.is_system_admin)?;
    Ok((StatusCode::CREATED, Json(CreateUserResponse { user_id })))
}

/// `POST /api/v1/admin/assignments` handler (`SystemAdmin` only).
pub async fn assign_company(
    State(auth): State<Arc<dyn AuthBackend>>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    Json(req): Json<AssignCompanyRequest>,
) -> Result<StatusCode, ApiError> {
    auth.assign_company(req.user_id, &req.company_id, &req.role)?;
    Ok(StatusCode::NO_CONTENT)
}
