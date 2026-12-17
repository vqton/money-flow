//! Server-derived session extractors, RBAC guards, and auth/admin endpoints (`SPEC-FND-002`).

use std::sync::Arc;

use app::gl::ActorContext;
use axum::Json;
use axum::extract::{FromRequestParts, State};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode};
use domain::auth::Role;
use domain::{CompanyId, UserId};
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

/// User summary DTO for `GET /api/v1/admin/users`.
#[derive(Debug, Clone, Serialize)]
pub struct AdminUserDto {
    /// User ID.
    pub id: String,
    /// Login username.
    pub username: String,
    /// Whether user is `SystemAdmin`.
    pub is_system_admin: bool,
}

/// Read-only Layer 1 System Master Data item DTO.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMasterItemDto {
    /// Dataset category (`ROLE`, `VOUCHER_TYPE`, `CURRENCY`, `UOM`, etc.).
    pub category: String,
    /// Dataset semantic version.
    pub version: String,
    /// Stable business code.
    pub code: String,
    /// Vietnamese display name.
    pub name_vi: String,
    /// English display name.
    pub name_en: String,
    /// Extra JSON metadata.
    pub metadata_json: String,
    /// Active flag.
    pub is_active: bool,
    /// Display sort order.
    pub sort_order: i64,
}

/// Company summary DTO for `GET /api/v1/admin/companies`.
#[derive(Debug, Clone, Serialize)]
pub struct AdminCompanyDto {
    /// Company Tax Code (`MST`).
    pub id: String,
    /// Company display name.
    pub name: String,
    /// Lifecycle status.
    pub status: String,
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

    /// Returns whether at least one user exists in `registry.db`.
    fn is_initialized(&self) -> Result<bool, ApiError> {
        Ok(true)
    }

    /// Creates the first `SystemAdmin` user on an uninitialized system.
    fn bootstrap_admin(&self, _username: &str, _password: &str) -> Result<UserId, ApiError> {
        Err(ApiError::forbidden("System is already initialized"))
    }

    /// Assigns a user's role for a tenant `company_id` (`SystemAdmin` only).
    fn assign_company(&self, user_id: UserId, company_id: &str, role: &str)
    -> Result<(), ApiError>;

    /// Looks up a user's assigned RBAC [`Role`] for a tenant `company_id`, returning `None` if unassigned.
    fn user_company_role(
        &self,
        user_id: UserId,
        company_id: CompanyId,
    ) -> Result<Option<Role>, ApiError>;

    /// Returns whether demo mode is enabled.
    fn is_demo_enabled(&self) -> bool {
        false
    }

    /// Lists all users (`SystemAdmin` only).
    fn list_users(&self) -> Result<Vec<AdminUserDto>, ApiError> {
        Ok(Vec::new())
    }

    /// Lists all registered companies (`SystemAdmin` only).
    fn list_companies(&self) -> Result<Vec<AdminCompanyDto>, ApiError> {
        Ok(Vec::new())
    }

    /// Creates a new client company in `registry.db` (`SystemAdmin` only).
    fn create_company(&self, _id: &str, _name: &str) -> Result<AdminCompanyDto, ApiError> {
        Err(ApiError::forbidden("not implemented"))
    }

    /// Runs an online backup (`VACUUM INTO`) for a client database (`SystemAdmin` only).
    fn backup_company_db(&self, _company_id: &str) -> Result<BackupResponse, ApiError> {
        Err(ApiError::forbidden("not implemented"))
    }

    /// Checks SQLite health metrics for a client database (`SystemAdmin` only).
    fn company_db_health(&self, _company_id: &str) -> Result<DbHealthResponse, ApiError> {
        Err(ApiError::forbidden("not implemented"))
    }

    /// Lists Layer 2 legal instruments.
    fn list_legal_instruments(&self) -> Result<Vec<LegalInstrumentDto>, ApiError> {
        Ok(Vec::new())
    }

    /// Lists Layer 2 regulatory datasets.
    fn list_regulatory_datasets(&self) -> Result<Vec<RegulatoryDatasetDto>, ApiError> {
        Ok(Vec::new())
    }

    /// Lists Layer 2 COA template rows for a dataset.
    fn list_dataset_coa(&self, _dataset_id: &str) -> Result<Vec<RegulatoryCoaDto>, ApiError> {
        Ok(Vec::new())
    }

    /// Lists Layer 1 built-in system master data (read-only).
    fn list_system_master_data(
        &self,
        _category: Option<&str>,
    ) -> Result<Vec<SystemMasterItemDto>, ApiError> {
        Ok(Vec::new())
    }

    /// Updates user active status or resets password (`SystemAdmin` only).
    fn update_user(
        &self,
        _user_id: &str,
        _is_active: Option<bool>,
        _password: Option<&str>,
    ) -> Result<(), ApiError> {
        Err(ApiError::forbidden("not implemented"))
    }

    /// Revokes a user's assignment from a client company (`SystemAdmin` only).
    fn revoke_assignment(&self, _user_id: &str, _company_id: &str) -> Result<(), ApiError> {
        Err(ApiError::forbidden("not implemented"))
    }

    /// Logs in as a demo user (`SystemAdmin` | `ChiefAccountant` | `Auditor`) when demo mode is enabled.
    fn demo_login(&self, _role: Option<&str>) -> Result<(String, UserId, String), ApiError> {
        Err(ApiError::forbidden("demo mode disabled"))
    }

    /// Switches an active demo session to another demo role.
    fn demo_switch_role(
        &self,
        _current_session_id: &str,
        _current_user_id: UserId,
        _role: &str,
    ) -> Result<(String, UserId, String), ApiError> {
        Err(ApiError::forbidden("demo mode disabled"))
    }
}

/// Extracts and verifies a `Bearer <token>` session from HTTP request headers.
pub(crate) fn extract_bearer_session(
    headers: &HeaderMap,
    auth: &dyn AuthBackend,
) -> Result<SessionContext, ApiError> {
    let header = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiError::unauthorized("missing authorization header"))?;
    let token = header
        .strip_prefix("Bearer ")
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| ApiError::unauthorized("invalid bearer token"))?;
    auth.resolve_session(token)
}

/// Resolves a server-derived [`ActorContext`] for `company_id`, rejecting `SystemAdmin` and
/// users not assigned to `company_id` with `403 Forbidden`.
pub(crate) fn resolve_company_actor(
    auth: &dyn AuthBackend,
    session: &SessionContext,
    company_id: CompanyId,
) -> Result<ActorContext, ApiError> {
    if session.is_system_admin {
        return Err(ApiError::forbidden(
            "system admin cannot access tenant accounting operations",
        ));
    }
    match auth.user_company_role(session.user_id, company_id)? {
        None | Some(Role::SystemAdmin) => {
            Err(ApiError::forbidden("user is not assigned to this company"))
        }
        Some(role) => Ok(ActorContext {
            company_id,
            user_id: session.user_id,
            role,
        }),
    }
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
        let ctx = extract_bearer_session(&parts.headers, state.as_ref())?;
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

/// `GET /api/v1/admin/users` handler (`SystemAdmin` only).
pub async fn list_users(
    State(auth): State<Arc<dyn AuthBackend>>,
    headers: HeaderMap,
) -> Result<Json<Vec<AdminUserDto>>, ApiError> {
    let session = extract_bearer_session(&headers, auth.as_ref())?;
    if !session.is_system_admin {
        return Err(ApiError::forbidden("system admin role required"));
    }
    Ok(Json(auth.list_users()?))
}

/// `GET /api/v1/admin/companies` handler (`SystemAdmin` only).
pub async fn list_companies(
    State(auth): State<Arc<dyn AuthBackend>>,
    headers: HeaderMap,
) -> Result<Json<Vec<AdminCompanyDto>>, ApiError> {
    let session = extract_bearer_session(&headers, auth.as_ref())?;
    if !session.is_system_admin {
        return Err(ApiError::forbidden("system admin role required"));
    }
    Ok(Json(auth.list_companies()?))
}

/// Request body for `POST /api/v1/admin/companies`.
#[derive(Debug, Deserialize)]
pub struct CreateCompanyRequest {
    /// Company Tax Code (MST).
    pub id: String,
    /// Legal company name.
    pub name: String,
}

/// `POST /api/v1/admin/companies` handler (`SystemAdmin` only).
pub async fn create_company(
    State(auth): State<Arc<dyn AuthBackend>>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    Json(req): Json<CreateCompanyRequest>,
) -> Result<(StatusCode, Json<AdminCompanyDto>), ApiError> {
    let id = req.id.trim();
    let name = req.name.trim();
    if id.is_empty() || name.is_empty() {
        return Err(ApiError::from(app::AppError::Validation(
            "id and name are required".to_owned(),
        )));
    }
    let created = auth.create_company(id, name)?;
    Ok((StatusCode::CREATED, Json(created)))
}

/// Response DTO for `POST /api/v1/admin/companies/{id}/backup`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackupResponse {
    /// Company identifier.
    pub company_id: String,
    /// Backup file path on disk.
    pub backup_path: String,
    /// SHA-256 hex digest of the backup file.
    pub sha256: String,
}

/// Response DTO for `GET /api/v1/admin/companies/{id}/health`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DbHealthResponse {
    /// Company identifier.
    pub company_id: String,
    /// Whether `PRAGMA integrity_check` passed.
    pub integrity_ok: bool,
    /// Main database file size in bytes.
    pub db_size_bytes: u64,
    /// Companion `-wal` file size in bytes.
    pub wal_size_bytes: u64,
    /// Highest applied migration version.
    pub schema_version: i64,
}

/// `POST /api/v1/admin/companies/{id}/backup` handler (`SystemAdmin` only).
pub async fn backup_company(
    State(auth): State<Arc<dyn AuthBackend>>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<Json<BackupResponse>, ApiError> {
    let out = auth.backup_company_db(id.trim())?;
    Ok(Json(out))
}

/// `GET /api/v1/admin/companies/{id}/health` handler (`SystemAdmin` only).
pub async fn company_health(
    State(auth): State<Arc<dyn AuthBackend>>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<Json<DbHealthResponse>, ApiError> {
    let out = auth.company_db_health(id.trim())?;
    Ok(Json(out))
}

/// Layer 2 legal instrument DTO.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LegalInstrumentDto {
    pub id: String,
    pub doc_number: String,
    pub title_vi: String,
    pub issuing_authority: String,
    pub effective_date: String,
    pub expiry_date: Option<String>,
    pub status: String,
    pub source_url: String,
}

/// Layer 2 regulatory dataset DTO.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegulatoryDatasetDto {
    pub id: String,
    pub code: String,
    pub version: String,
    pub regime_code: String,
    pub title_vi: String,
    pub effective_from: String,
    pub effective_to: Option<String>,
    pub status: String,
    pub checksum: String,
    pub legal_instrument_id: String,
}

/// Layer 2 COA template row DTO.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegulatoryCoaDto {
    pub account_code: String,
    pub name_vi: String,
    pub level: i64,
    pub parent_code: Option<String>,
    pub normal_balance: String,
}

/// `GET /api/v1/regulatory/instruments` handler.
pub async fn list_legal_instruments(
    State(auth): State<Arc<dyn AuthBackend>>,
    headers: HeaderMap,
) -> Result<Json<Vec<LegalInstrumentDto>>, ApiError> {
    let _session = extract_bearer_session(&headers, auth.as_ref())?;
    Ok(Json(auth.list_legal_instruments()?))
}

/// `GET /api/v1/regulatory/datasets` handler.
pub async fn list_regulatory_datasets(
    State(auth): State<Arc<dyn AuthBackend>>,
    headers: HeaderMap,
) -> Result<Json<Vec<RegulatoryDatasetDto>>, ApiError> {
    let _session = extract_bearer_session(&headers, auth.as_ref())?;
    Ok(Json(auth.list_regulatory_datasets()?))
}

/// `GET /api/v1/regulatory/datasets/{id}/coa` handler.
pub async fn list_dataset_coa(
    State(auth): State<Arc<dyn AuthBackend>>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Result<Json<Vec<RegulatoryCoaDto>>, ApiError> {
    let _session = extract_bearer_session(&headers, auth.as_ref())?;
    Ok(Json(auth.list_dataset_coa(id.trim())?))
}

/// Query parameters for `GET /api/v1/system/master-data`.
#[derive(Debug, Deserialize)]
pub struct SystemMasterQuery {
    /// Optional category filter.
    pub category: Option<String>,
}

/// `GET /api/v1/system/master-data` handler (authenticated, read-only).
pub async fn list_system_master_data(
    State(auth): State<Arc<dyn AuthBackend>>,
    headers: HeaderMap,
    axum::extract::Query(q): axum::extract::Query<SystemMasterQuery>,
) -> Result<Json<Vec<SystemMasterItemDto>>, ApiError> {
    let _session = extract_bearer_session(&headers, auth.as_ref())?;
    Ok(Json(auth.list_system_master_data(q.category.as_deref())?))
}

/// Request body for `PATCH /api/v1/admin/users/{id}`.
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    /// Optional active flag (`true` = active, `false` = locked).
    pub is_active: Option<bool>,
    /// Optional new password.
    pub password: Option<String>,
}

/// `PATCH /api/v1/admin/users/{id}` handler (`SystemAdmin` only).
pub async fn update_user(
    State(auth): State<Arc<dyn AuthBackend>>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    axum::extract::Path(user_id): axum::extract::Path<String>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<StatusCode, ApiError> {
    auth.update_user(&user_id, req.is_active, req.password.as_deref())?;
    Ok(StatusCode::NO_CONTENT)
}

/// Request body for `DELETE /api/v1/admin/assignments`.
#[derive(Debug, Deserialize)]
pub struct RevokeAssignmentRequest {
    /// User ID.
    pub user_id: String,
    /// Company ID (MST).
    pub company_id: String,
}

/// `DELETE /api/v1/admin/assignments` handler (`SystemAdmin` only).
pub async fn revoke_assignment(
    State(auth): State<Arc<dyn AuthBackend>>,
    RequireSystemAdmin(_admin): RequireSystemAdmin,
    Json(req): Json<RevokeAssignmentRequest>,
) -> Result<StatusCode, ApiError> {
    auth.revoke_assignment(&req.user_id, &req.company_id)?;
    Ok(StatusCode::NO_CONTENT)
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

/// `GET /api/v1/auth/bootstrap-status` response payload.
#[derive(Debug, Serialize)]
pub struct BootstrapStatusResponse {
    /// Whether an initial admin user already exists.
    pub initialized: bool,
    /// Whether 1-click Demo Mode is enabled.
    pub demo_enabled: bool,
}

/// `POST /api/v1/auth/bootstrap` request payload.
#[derive(Debug, Deserialize)]
pub struct BootstrapRequest {
    /// Initial admin username.
    pub username: String,
    /// Initial admin password.
    pub password: String,
}

/// `GET /api/v1/auth/bootstrap-status` handler.
pub async fn bootstrap_status(
    State(auth): State<Arc<dyn AuthBackend>>,
) -> Result<Json<BootstrapStatusResponse>, ApiError> {
    let initialized = auth.is_initialized()?;
    let demo_enabled = auth.is_demo_enabled();
    Ok(Json(BootstrapStatusResponse {
        initialized,
        demo_enabled,
    }))
}

/// `POST /api/v1/auth/bootstrap` handler.
pub async fn bootstrap_admin(
    State(auth): State<Arc<dyn AuthBackend>>,
    Json(req): Json<BootstrapRequest>,
) -> Result<(StatusCode, Json<CreateUserResponse>), ApiError> {
    let user_id = auth.bootstrap_admin(&req.username, &req.password)?;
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

/// `POST /api/v1/auth/demo-login` request payload.
#[derive(Debug, Deserialize)]
pub struct DemoLoginRequest {
    /// Optional target demo role (`SystemAdmin` | `ChiefAccountant` | `Auditor`). Defaults to `SystemAdmin`.
    pub role: Option<String>,
}

/// `POST /api/v1/auth/demo-switch-role` request payload.
#[derive(Debug, Deserialize)]
pub struct DemoSwitchRoleRequest {
    /// Target demo role (`SystemAdmin` | `ChiefAccountant` | `Auditor`).
    pub role: String,
}

/// `POST /api/v1/auth/demo-login` handler.
pub async fn demo_login(
    State(auth): State<Arc<dyn AuthBackend>>,
    body: Option<Json<DemoLoginRequest>>,
) -> Result<Json<LoginResponse>, ApiError> {
    let role = body.and_then(|Json(r)| r.role);
    let (token, user_id, expires_at) = auth.demo_login(role.as_deref())?;
    Ok(Json(LoginResponse {
        token,
        user_id,
        expires_at,
    }))
}

/// `POST /api/v1/auth/demo-switch-role` handler.
pub async fn demo_switch_role(
    State(auth): State<Arc<dyn AuthBackend>>,
    headers: axum::http::HeaderMap,
    Json(req): Json<DemoSwitchRoleRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let bearer = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .ok_or_else(|| ApiError::unauthorized("missing bearer token"))?;
    let session = auth.resolve_session(bearer)?;
    let (token, user_id, expires_at) =
        auth.demo_switch_role(&session.session_id, session.user_id, &req.role)?;
    Ok(Json(LoginResponse {
        token,
        user_id,
        expires_at,
    }))
}

/// Extracts verified `(SessionContext, CompanyId, Role)` from `Authorization: Bearer` and `X-Company-Id` headers.
pub fn extract_tenant(
    auth: &dyn AuthBackend,
    headers: &axum::http::HeaderMap,
) -> Result<(SessionContext, CompanyId, Role), ApiError> {
    let bearer = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .ok_or_else(|| ApiError::unauthorized("missing bearer token"))?;
    let session = auth.resolve_session(bearer)?;
    let cid_raw = headers
        .get("x-company-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ApiError::unauthorized("missing X-Company-Id header"))?;
    let company_id = CompanyId::new(cid_raw);
    let role = auth
        .user_company_role(session.user_id, company_id)?
        .ok_or_else(|| ApiError::forbidden("user is not assigned to this company"))?;
    Ok((session, company_id, role))
}
