//! HTTP routes and DTOs for `INV`, `FA`, `COST` (`SPEC-INV-001`, `SPEC-FA-001`, `SPEC-COST-001`).

use app::inv_fa_cost::{
    CostPool, CostRepo, CostService, FaAsset, FaRepo, FaService, InvItem, InvRepo, InvService,
};
use app::ports::AuditSink;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use domain::ids::CompanyId;
use domain::inv::CostingMethod;
use domain::money::Money;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::ApiError;
use crate::auth::{AuthBackend, extract_bearer_session, resolve_company_actor};

/// State required by `INV` / `FA` / `COST` routes.
pub struct InvFaCostState<R, A> {
    pub auth: Arc<dyn AuthBackend>,
    pub repo: Arc<R>,
    pub audit: Arc<A>,
}

impl<R, A> Clone for InvFaCostState<R, A> {
    fn clone(&self) -> Self {
        Self {
            auth: Arc::clone(&self.auth),
            repo: Arc::clone(&self.repo),
            audit: Arc::clone(&self.audit),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateInvItemRequest {
    pub sku: String,
    pub name: String,
    #[serde(default)]
    pub costing_method: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct InvItemDto {
    pub id: i64,
    pub sku: String,
    pub name: String,
    pub active: bool,
}

impl From<InvItem> for InvItemDto {
    fn from(i: InvItem) -> Self {
        Self {
            id: i.id,
            sku: i.sku,
            name: i.name,
            active: i.active,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateFaAssetRequest {
    pub asset_code: String,
    pub name: String,
    pub cost: String,
    pub useful_life_months: i64,
    #[serde(default)]
    pub is_passenger_car_under_9_seats: bool,
}

#[derive(Debug, Serialize)]
pub struct FaAssetDto {
    pub id: i64,
    pub asset_code: String,
    pub name: String,
    pub cost: String,
    pub useful_life_months: i64,
}

impl From<FaAsset> for FaAssetDto {
    fn from(a: FaAsset) -> Self {
        Self {
            id: a.id,
            asset_code: a.asset_code,
            name: a.name,
            cost: a.cost.as_decimal().to_string(),
            useful_life_months: a.useful_life_months,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FaDepreciationDto {
    pub tax_depreciable_basis: String,
    pub monthly_depreciation: String,
}

#[derive(Debug, Deserialize)]
pub struct UpsertCostPoolRequest {
    pub period_ym: String,
    pub opening_wip_154: String,
    pub direct_material_621: String,
    pub direct_labor_622: String,
    pub overhead_627: String,
    pub closing_wip_154: String,
}

#[derive(Debug, Serialize)]
pub struct CostPoolDto {
    pub id: i64,
    pub period_ym: String,
}

impl From<CostPool> for CostPoolDto {
    fn from(p: CostPool) -> Self {
        Self {
            id: p.id,
            period_ym: p.period_ym,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FinishedGoodsCostDto {
    pub period_ym: String,
    pub finished_goods_cost: String,
}

/// Mounts `/inv/*`, `/fa/*`, `/cost/*` routes.
pub fn inv_fa_cost_router<R, A>(state: InvFaCostState<R, A>) -> Router
where
    R: InvRepo + FaRepo + CostRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/api/v1/companies/{id}/inv/items",
            post(create_item::<R, A>).get(list_items::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/fa/assets",
            post(create_asset::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/fa/assets/{asset_id}/depreciation",
            get(get_depreciation::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/cost/pools",
            post(upsert_pool::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/cost/pools/{period_ym}/finished-cost",
            get(get_finished_cost::<R, A>),
        )
        .with_state(state)
}

async fn create_item<R, A>(
    State(state): State<InvFaCostState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateInvItemRequest>,
) -> Result<(StatusCode, Json<InvItemDto>), ApiError>
where
    R: InvRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let method = match req.costing_method.as_deref() {
        Some("FIFO") => CostingMethod::Fifo,
        Some("WEIGHTED_AVG_PERPETUAL") => CostingMethod::WeightedAveragePerpetual,
        Some("SPECIFIC_ID") => CostingMethod::SpecificIdentification,
        _ => CostingMethod::WeightedAverageMonthly,
    };
    let svc = InvService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let item = svc.create_item(
        actor.user_id,
        actor.role,
        company_id,
        &req.sku,
        &req.name,
        method,
    )?;
    Ok((StatusCode::CREATED, Json(item.into())))
}

async fn list_items<R, A>(
    State(state): State<InvFaCostState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<Vec<InvItemDto>>, ApiError>
where
    R: InvRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let items = state.repo.list_items(company_id)?;
    Ok(Json(items.into_iter().map(Into::into).collect()))
}

async fn create_asset<R, A>(
    State(state): State<InvFaCostState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateFaAssetRequest>,
) -> Result<(StatusCode, Json<FaAssetDto>), ApiError>
where
    R: FaRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let cost = Money::parse_exact(&req.cost)?;
    let svc = FaService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let asset = svc.create_asset(
        actor.user_id,
        actor.role,
        company_id,
        &req.asset_code,
        &req.name,
        cost,
        req.useful_life_months,
        req.is_passenger_car_under_9_seats,
    )?;
    Ok((StatusCode::CREATED, Json(asset.into())))
}

async fn get_depreciation<R, A>(
    State(state): State<InvFaCostState<R, A>>,
    headers: HeaderMap,
    Path((company_id, asset_id)): Path<(CompanyId, i64)>,
) -> Result<Json<FaDepreciationDto>, ApiError>
where
    R: FaRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = FaService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let (basis, monthly) = svc.monthly_depreciation(company_id, asset_id)?;
    Ok(Json(FaDepreciationDto {
        tax_depreciable_basis: basis.as_decimal().to_string(),
        monthly_depreciation: monthly.as_decimal().to_string(),
    }))
}

async fn upsert_pool<R, A>(
    State(state): State<InvFaCostState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<UpsertCostPoolRequest>,
) -> Result<Json<CostPoolDto>, ApiError>
where
    R: CostRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = CostService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let pool = svc.upsert_pool(
        actor.user_id,
        actor.role,
        company_id,
        &req.period_ym,
        Money::parse_exact(&req.opening_wip_154)?,
        Money::parse_exact(&req.direct_material_621)?,
        Money::parse_exact(&req.direct_labor_622)?,
        Money::parse_exact(&req.overhead_627)?,
        Money::parse_exact(&req.closing_wip_154)?,
    )?;
    Ok(Json(pool.into()))
}

async fn get_finished_cost<R, A>(
    State(state): State<InvFaCostState<R, A>>,
    headers: HeaderMap,
    Path((company_id, period_ym)): Path<(CompanyId, String)>,
) -> Result<Json<FinishedGoodsCostDto>, ApiError>
where
    R: CostRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = CostService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let fg = svc.finished_goods_cost(company_id, &period_ym)?;
    Ok(Json(FinishedGoodsCostDto {
        period_ym,
        finished_goods_cost: fg.as_decimal().to_string(),
    }))
}
