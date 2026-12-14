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

/// Master data item DTO.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterDataItemDto {
    /// Business code.
    pub code: String,
    /// Display name.
    pub name: String,
}

/// Request payload for upserting a master data item.
#[derive(Debug, Deserialize)]
pub struct UpsertMasterDataRequest {
    /// Business code.
    pub code: String,
    /// Display name.
    pub name: String,
}

/// Persistence port for Master Data.
pub trait MasterDataBackend: Send + Sync {
    /// Lists items for `kind` (`coa` | `partners` | `items`).
    fn list(&self, company_id: &str, kind: &str) -> Result<Vec<MasterDataItemDto>, ApiError>;
    /// Upserts an item for `kind` (`coa` | `partners` | `items`).
    fn upsert(
        &self,
        company_id: &str,
        kind: &str,
        code: &str,
        name: &str,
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
    let item = state
        .repo
        .upsert(company_id.as_str(), &kind, &req.code, &req.name)?;
    Ok((StatusCode::CREATED, Json(item)))
}

/// Builds `/api/v1/master-data/:kind` router.
pub fn master_data_router(auth: Arc<dyn AuthBackend>, repo: Arc<dyn MasterDataBackend>) -> Router {
    let state = MasterDataState { auth, repo };
    Router::new()
        .route(
            "/api/v1/master-data/{kind}",
            get(list_master_data).post(upsert_master_data),
        )
        .with_state(state)
}
