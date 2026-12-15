//! Master Data HTTP routes (`COA`, `Partners`, `Items`).

use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use domain::auth::Role;
use serde::{Deserialize, Serialize};

use crate::auth::{AuthBackend, extract_tenant};
use crate::error::ApiError;

fn default_true() -> bool {
    true
}

/// Master data item DTO.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterDataItemDto {
    /// Business code.
    pub code: String,
    /// Display name.
    pub name: String,
    /// Active status (false = soft-deactivated).
    #[serde(default = "default_true")]
    pub is_active: bool,
    /// Optional kind-specific attributes (tax_code, unit, vat_rate, etc.).
    #[serde(default)]
    pub details: serde_json::Value,
}

/// Request payload for upserting a master data item.
#[derive(Debug, Deserialize)]
pub struct UpsertMasterDataRequest {
    /// Business code.
    pub code: String,
    /// Display name.
    pub name: String,
    /// Optional kind-specific attributes.
    #[serde(default)]
    pub details: serde_json::Value,
}

/// Request payload for toggling active status.
#[derive(Debug, Deserialize)]
pub struct SetActiveRequest {
    /// Target active status.
    pub is_active: bool,
}

/// Persistence port for Master Data.
pub trait MasterDataBackend: Send + Sync {
    /// Lists items for `kind` (`coa` | `partners` | `items` | `bank_accounts` | `assets`).
    fn list(&self, company_id: &str, kind: &str) -> Result<Vec<MasterDataItemDto>, ApiError>;
    /// Upserts an item for `kind`.
    fn upsert(
        &self,
        company_id: &str,
        kind: &str,
        code: &str,
        name: &str,
        details: &serde_json::Value,
    ) -> Result<MasterDataItemDto, ApiError>;
    /// Sets `is_active` status for an item.
    fn set_active(
        &self,
        company_id: &str,
        kind: &str,
        code: &str,
        is_active: bool,
    ) -> Result<MasterDataItemDto, ApiError>;
}

/// Combined state for Master Data routes.
#[derive(Clone)]
pub struct MasterDataState {
    /// Auth backend for tenant extraction.
    pub auth: Arc<dyn AuthBackend>,
    /// Master data backend.
    pub repo: Arc<dyn MasterDataBackend>,
}

impl axum::extract::FromRef<MasterDataState> for Arc<dyn AuthBackend> {
    fn from_ref(state: &MasterDataState) -> Self {
        Arc::clone(&state.auth)
    }
}

async fn list_master_data(
    State(state): State<MasterDataState>,
    headers: HeaderMap,
    Path(kind): Path<String>,
) -> Result<Json<Vec<MasterDataItemDto>>, ApiError> {
    let (_session, company_id, _role) = extract_tenant(state.auth.as_ref(), &headers)?;
    let items = state.repo.list(company_id.as_str(), &kind)?;
    Ok(Json(items))
}

async fn upsert_master_data(
    State(state): State<MasterDataState>,
    headers: HeaderMap,
    Path(kind): Path<String>,
    Json(req): Json<UpsertMasterDataRequest>,
) -> Result<(StatusCode, Json<MasterDataItemDto>), ApiError> {
    let (_session, company_id, role) = extract_tenant(state.auth.as_ref(), &headers)?;
    if !matches!(role, Role::ChiefAccountant | Role::ClientAccountant) {
        return Err(ApiError::forbidden(
            "only ChiefAccountant or ClientAccountant may modify master data",
        ));
    }
    if req.code.trim().is_empty() || req.name.trim().is_empty() {
        return Err(ApiError::from(app::AppError::Validation(
            "code and name are required".to_owned(),
        )));
    }
    let item = state.repo.upsert(
        company_id.as_str(),
        &kind,
        &req.code,
        &req.name,
        &req.details,
    )?;
    Ok((StatusCode::CREATED, Json(item)))
}

async fn set_master_data_active(
    State(state): State<MasterDataState>,
    headers: HeaderMap,
    Path((kind, code)): Path<(String, String)>,
    Json(req): Json<SetActiveRequest>,
) -> Result<Json<MasterDataItemDto>, ApiError> {
    let (_session, company_id, role) = extract_tenant(state.auth.as_ref(), &headers)?;
    if !matches!(role, Role::ChiefAccountant | Role::ClientAccountant) {
        return Err(ApiError::forbidden(
            "only ChiefAccountant or ClientAccountant may modify master data",
        ));
    }
    let item = state
        .repo
        .set_active(company_id.as_str(), &kind, &code, req.is_active)?;
    Ok(Json(item))
}

/// Builds `/api/v1/master-data/:kind` router.
pub fn master_data_router(auth: Arc<dyn AuthBackend>, repo: Arc<dyn MasterDataBackend>) -> Router {
    let state = MasterDataState { auth, repo };
    Router::new()
        .route(
            "/api/v1/master-data/{kind}",
            get(list_master_data).post(upsert_master_data),
        )
        .route(
            "/api/v1/master-data/{kind}/{code}",
            axum::routing::patch(set_master_data_active),
        )
        .with_state(state)
}
