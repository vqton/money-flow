//! Bank Reconciliation HTTP routes (`/api/v1/bank-reconcile/*`).

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use domain::Money;
use domain::auth::Role;
use serde::{Deserialize, Serialize};

use crate::auth::{AuthBackend, extract_tenant};
use crate::error::ApiError;

/// Bank statement line DTO.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankLineDto {
    /// Line UUID.
    pub id: String,
    /// Transaction date (`YYYY-MM-DD`).
    pub tx_date: String,
    /// Description.
    pub description: String,
    /// Signed decimal amount as string.
    pub amount: String,
    /// Whether matched.
    pub matched: bool,
}

/// Import line input.
#[derive(Debug, Clone, Deserialize)]
pub struct ImportBankLineDto {
    /// Transaction date (`YYYY-MM-DD`).
    pub tx_date: String,
    /// Description.
    pub description: String,
    /// Signed decimal amount as string.
    pub amount: String,
}

/// `POST /api/v1/bank-reconcile/import` request payload.
#[derive(Debug, Deserialize)]
pub struct ImportBankLinesRequest {
    /// Lines to import.
    pub lines: Vec<ImportBankLineDto>,
}

/// Persistence port for Bank Reconciliation.
pub trait BankReconcileBackend: Send + Sync {
    /// Lists bank statement lines for `company_id`.
    fn list_lines(&self, company_id: &str) -> Result<Vec<BankLineDto>, ApiError>;
    /// Imports bank statement lines for `company_id`.
    fn import_lines(
        &self,
        company_id: &str,
        actor: &str,
        lines: Vec<ImportBankLineDto>,
    ) -> Result<usize, ApiError>;
    /// Toggles matched/unmatched status for `line_id`.
    fn toggle_line(&self, company_id: &str, actor: &str, line_id: &str) -> Result<bool, ApiError>;
}

/// Combined state for Bank Reconciliation routes.
#[derive(Clone)]
pub struct BankReconcileState {
    /// Auth backend.
    pub auth: Arc<dyn AuthBackend>,
    /// Bank reconcile backend.
    pub repo: Arc<dyn BankReconcileBackend>,
}

impl axum::extract::FromRef<BankReconcileState> for Arc<dyn AuthBackend> {
    fn from_ref(state: &BankReconcileState) -> Self {
        Arc::clone(&state.auth)
    }
}

async fn list_lines(
    State(state): State<BankReconcileState>,
    headers: HeaderMap,
) -> Result<Json<Vec<BankLineDto>>, ApiError> {
    let (_session, company_id, _role) = extract_tenant(state.auth.as_ref(), &headers)?;
    let lines = state.repo.list_lines(company_id.as_str())?;
    Ok(Json(lines))
}

/// `POST /api/v1/bank-reconcile/import` response payload.
#[derive(Debug, Serialize)]
pub struct ImportBankLinesResponse {
    /// Number of imported lines.
    pub imported: usize,
}

/// `POST /api/v1/bank-reconcile/lines/{id}/toggle` response payload.
#[derive(Debug, Serialize)]
pub struct ToggleBankLineResponse {
    /// Line ID.
    pub id: String,
    /// New matched state.
    pub matched: bool,
}

async fn import_lines(
    State(state): State<BankReconcileState>,
    headers: HeaderMap,
    Json(req): Json<ImportBankLinesRequest>,
) -> Result<(StatusCode, Json<ImportBankLinesResponse>), ApiError> {
    let (session, company_id, role) = extract_tenant(state.auth.as_ref(), &headers)?;
    if !matches!(role, Role::ChiefAccountant | Role::ClientAccountant) {
        return Err(ApiError::forbidden(
            "only ChiefAccountant or ClientAccountant may import bank statements",
        ));
    }
    for line in &req.lines {
        if Money::parse_exact(line.amount.trim()).is_err() {
            return Err(ApiError::from(app::AppError::Validation(format!(
                "invalid decimal amount '{}'",
                line.amount
            ))));
        }
    }
    let actor = session.user_id.0.to_string();
    let count = state
        .repo
        .import_lines(company_id.as_str(), &actor, req.lines)?;
    Ok((
        StatusCode::CREATED,
        Json(ImportBankLinesResponse { imported: count }),
    ))
}

async fn toggle_line(
    State(state): State<BankReconcileState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<ToggleBankLineResponse>, ApiError> {
    let (session, company_id, role) = extract_tenant(state.auth.as_ref(), &headers)?;
    if !matches!(role, Role::ChiefAccountant | Role::ClientAccountant) {
        return Err(ApiError::forbidden(
            "only ChiefAccountant or ClientAccountant may reconcile bank lines",
        ));
    }
    let actor = session.user_id.0.to_string();
    let matched = state.repo.toggle_line(company_id.as_str(), &actor, &id)?;
    Ok(Json(ToggleBankLineResponse { id, matched }))
}

/// Builds `/api/v1/bank-reconcile/*` router.
pub fn bank_reconcile_router(
    auth: Arc<dyn AuthBackend>,
    repo: Arc<dyn BankReconcileBackend>,
) -> Router {
    let state = BankReconcileState { auth, repo };
    Router::new()
        .route("/api/v1/bank-reconcile/lines", get(list_lines))
        .route("/api/v1/bank-reconcile/import", post(import_lines))
        .route(
            "/api/v1/bank-reconcile/lines/{id}/toggle",
            post(toggle_line),
        )
        .with_state(state)
}
