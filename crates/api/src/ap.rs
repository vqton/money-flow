//! HTTP routes and DTOs for Accounts Payable (`SPEC-AP-001`).

use app::ap::{ApRepo, ApService, VendorBill, VendorBillStatus};
use app::ports::AuditSink;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use domain::ap::{AgingBucket, Supplier, ThreeWayMatchInput};
use domain::ids::CompanyId;
use domain::money::Money;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::ApiError;
use crate::auth::{AuthBackend, extract_bearer_session, resolve_company_actor};

/// State required by AP routes.
pub struct ApApiState<R: ApRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static> {
    pub auth: Arc<dyn AuthBackend>,
    pub repo: Arc<R>,
    pub audit: Arc<A>,
}

impl<R: ApRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static> Clone
    for ApApiState<R, A>
{
    fn clone(&self) -> Self {
        Self {
            auth: Arc::clone(&self.auth),
            repo: Arc::clone(&self.repo),
            audit: Arc::clone(&self.audit),
        }
    }
}

/// Request to create a supplier.
#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct CreateSupplierRequest {
    pub tax_code: String,
    pub name: String,
    #[serde(default)]
    pub is_foreign: bool,
    #[serde(default)]
    pub is_related_party: bool,
}

/// Supplier response DTO.
#[derive(Debug, Serialize, ts_rs::TS)]
pub struct SupplierDto {
    pub id: i64,
    pub tax_code: String,
    pub name: String,
    pub is_foreign: bool,
    pub is_related_party: bool,
    pub active: bool,
}

impl From<Supplier> for SupplierDto {
    fn from(s: Supplier) -> Self {
        Self {
            id: s.id,
            tax_code: s.tax_code,
            name: s.name,
            is_foreign: s.is_foreign,
            is_related_party: s.is_related_party,
            active: s.active,
        }
    }
}

/// Request to create a draft vendor bill.
#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct CreateBillRequest {
    pub supplier_id: i64,
    pub bill_no: String,
    pub total_amount: String,
    pub due_date: String,
}

/// Request to post a vendor bill with 3-way match inputs.
#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct PostBillRequest {
    pub po_qty: String,
    pub gr_qty: String,
    pub bill_qty: String,
    pub po_unit_price: String,
    pub bill_unit_price: String,
}

/// Request to void a vendor bill.
#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct VoidBillRequest {
    pub reason: String,
}

/// Vendor bill response DTO.
#[derive(Debug, Serialize, ts_rs::TS)]
pub struct VendorBillDto {
    pub id: i64,
    pub supplier_id: i64,
    pub bill_no: String,
    pub total_amount: String,
    pub outstanding_amount: String,
    pub due_date: String,
    pub status: &'static str,
}

impl From<VendorBill> for VendorBillDto {
    fn from(b: VendorBill) -> Self {
        Self {
            id: b.id,
            supplier_id: b.supplier_id,
            bill_no: b.bill_no,
            total_amount: b.total_amount.as_decimal().to_string(),
            outstanding_amount: b.outstanding_amount.as_decimal().to_string(),
            due_date: b.due_date,
            status: match b.status {
                VendorBillStatus::Draft => "DRAFT",
                VendorBillStatus::Posted => "POSTED",
                VendorBillStatus::Voided => "VOIDED",
            },
        }
    }
}

/// Aging query parameters.
#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct AgingQuery {
    pub as_of: String,
}

/// Aging row DTO.
#[derive(Debug, Serialize, ts_rs::TS)]
pub struct ApAgingDto {
    pub supplier_id: i64,
    pub bill_id: i64,
    pub outstanding_amount: String,
    pub bucket: &'static str,
}

fn bucket_str(b: AgingBucket) -> &'static str {
    match b {
        AgingBucket::Current => "CURRENT",
        AgingBucket::Days1To30 => "1-30",
        AgingBucket::Days31To60 => "31-60",
        AgingBucket::Days61To90 => "61-90",
        AgingBucket::DaysOver90 => "90+",
    }
}

/// Mounts AP routes under `/api/v1/companies/{id}/ap/*`.
pub fn ap_router<R: ApRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    state: ApApiState<R, A>,
) -> Router {
    Router::new()
        .route(
            "/api/v1/companies/{id}/ap/suppliers",
            post(create_supplier::<R, A>).get(list_suppliers::<R, A>),
        )
        .route("/api/v1/companies/{id}/ap/bills", post(create_bill::<R, A>))
        .route(
            "/api/v1/companies/{id}/ap/bills/{bill_id}/post",
            post(post_bill::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/ap/bills/{bill_id}/void",
            post(void_bill::<R, A>),
        )
        .route("/api/v1/companies/{id}/ap/aging", get(get_aging::<R, A>))
        .with_state(state)
}

async fn create_supplier<
    R: ApRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
>(
    State(state): State<ApApiState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateSupplierRequest>,
) -> Result<(StatusCode, Json<SupplierDto>), ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor_ctx = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let role = actor_ctx.role;
    let svc = ApService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let sup = svc.create_supplier(
        role,
        company_id,
        &req.tax_code,
        &req.name,
        req.is_foreign,
        req.is_related_party,
    )?;
    Ok((StatusCode::CREATED, Json(sup.into())))
}

async fn list_suppliers<R: ApRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ApApiState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<Vec<SupplierDto>>, ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = ApService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let list = svc.list_suppliers(company_id)?;
    Ok(Json(list.into_iter().map(Into::into).collect()))
}

async fn create_bill<R: ApRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ApApiState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateBillRequest>,
) -> Result<(StatusCode, Json<VendorBillDto>), ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let total = Money::parse_exact(&req.total_amount)?;
    let bill = state.repo.create_bill_draft(
        company_id,
        req.supplier_id,
        &req.bill_no,
        total,
        &req.due_date,
    )?;
    Ok((StatusCode::CREATED, Json(bill.into())))
}

async fn post_bill<R: ApRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ApApiState<R, A>>,
    headers: HeaderMap,
    Path((company_id, bill_id)): Path<(CompanyId, i64)>,
    Json(req): Json<PostBillRequest>,
) -> Result<Json<VendorBillDto>, ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor_ctx = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let (actor, role) = (actor_ctx.user_id, actor_ctx.role);
    let match_input = ThreeWayMatchInput {
        po_qty: Money::parse_exact(&req.po_qty)?.as_decimal(),
        gr_qty: Money::parse_exact(&req.gr_qty)?.as_decimal(),
        bill_qty: Money::parse_exact(&req.bill_qty)?.as_decimal(),
        po_unit_price: Money::parse_exact(&req.po_unit_price)?,
        bill_unit_price: Money::parse_exact(&req.bill_unit_price)?,
    };
    let svc = ApService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let updated = svc.post_bill(actor, role, company_id, bill_id, &match_input)?;
    Ok(Json(updated.into()))
}

async fn void_bill<R: ApRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ApApiState<R, A>>,
    headers: HeaderMap,
    Path((company_id, bill_id)): Path<(CompanyId, i64)>,
    Json(req): Json<VoidBillRequest>,
) -> Result<Json<VendorBillDto>, ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor_ctx = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let (actor, role) = (actor_ctx.user_id, actor_ctx.role);
    let svc = ApService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let updated = svc.void_bill(actor, role, company_id, bill_id, &req.reason)?;
    Ok(Json(updated.into()))
}

fn parse_ymd_days(s: &str) -> Option<i64> {
    let mut parts = s.trim().split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

async fn get_aging<R: ApRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ApApiState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Query(q): Query<AgingQuery>,
) -> Result<Json<Vec<ApAgingDto>>, ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let as_of_days = parse_ymd_days(&q.as_of)
        .ok_or_else(|| app::AppError::Validation("as_of must be YYYY-MM-DD".into()))?;
    let svc = ApService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let rows = svc.aging(company_id, |due| {
        parse_ymd_days(due).map_or(0, |d| as_of_days - d)
    })?;
    Ok(Json(
        rows.into_iter()
            .map(|r| ApAgingDto {
                supplier_id: r.supplier_id,
                bill_id: r.bill_id,
                outstanding_amount: r.outstanding_amount.as_decimal().to_string(),
                bucket: bucket_str(r.bucket),
            })
            .collect(),
    ))
}
