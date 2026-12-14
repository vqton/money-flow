//! Audit Logs HTTP route (`GET /api/v1/admin/audit-logs`).

use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use domain::auth::Role;
use serde::{Deserialize, Serialize};

use crate::auth::{AuthBackend, extract_tenant};
use crate::error::ApiError;

/// Audit log entry DTO.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogDto {
    /// Timestamp.
    pub ts: String,
    /// Actor.
    pub actor: String,
    /// Action.
    pub action: String,
    /// Target entity ID.
    pub target: String,
}

/// Query parameters for `GET /api/v1/admin/audit-logs`.
#[derive(Debug, Deserialize)]
pub struct AuditLogsQuery {
    /// Optional search filter.
    pub q: Option<String>,
    /// Optional limit (default 100).
    pub limit: Option<usize>,
}

/// Persistence port for Audit Logs.
pub trait AuditLogsBackend: Send + Sync {
    /// Lists audit logs for `company_id`.
    fn list_logs(
        &self,
        company_id: &str,
        query: Option<&str>,
        limit: usize,
    ) -> Result<Vec<AuditLogDto>, ApiError>;
}

/// Combined state for Audit Logs route.
#[derive(Clone)]
pub struct AuditLogsState {
    /// Auth backend.
    pub auth: Arc<dyn AuthBackend>,
    /// Audit logs backend.
    pub repo: Arc<dyn AuditLogsBackend>,
}

impl axum::extract::FromRef<AuditLogsState> for Arc<dyn AuthBackend> {
    fn from_ref(state: &AuditLogsState) -> Self {
        Arc::clone(&state.auth)
    }
}

async fn list_audit_logs(
    State(state): State<AuditLogsState>,
    headers: HeaderMap,
    Query(params): Query<AuditLogsQuery>,
) -> Result<Json<Vec<AuditLogDto>>, ApiError> {
    let (_session, company_id, role) = extract_tenant(state.auth.as_ref(), &headers)?;
    if !matches!(
        role,
        Role::SystemAdmin | Role::ChiefAccountant | Role::Auditor | Role::FirmOwner
    ) {
        return Err(ApiError::forbidden(
            "role is not authorized to view audit logs",
        ));
    }
    let logs = state.repo.list_logs(
        company_id.as_str(),
        params.q.as_deref(),
        params.limit.unwrap_or(100),
    )?;
    Ok(Json(logs))
}

/// Builds `/api/v1/admin/audit-logs` router.
pub fn audit_logs_router(auth: Arc<dyn AuthBackend>, repo: Arc<dyn AuditLogsBackend>) -> Router {
    let state = AuditLogsState { auth, repo };
    Router::new()
        .route("/api/v1/admin/audit-logs", get(list_audit_logs))
        .with_state(state)
}
