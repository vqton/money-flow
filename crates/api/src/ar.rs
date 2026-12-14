//! HTTP routes and DTOs for Accounts Receivable (`SPEC-AR-001`).

use app::ar::{ArRepo, ArService, SalesInvoice, SalesInvoiceStatus};
use app::ports::AuditSink;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use domain::ap::AgingBucket;
use domain::ar::{Customer, RevenueRecognitionMode};
use domain::ids::CompanyId;
use domain::money::Money;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::ApiError;
use crate::auth::{AuthBackend, extract_bearer_session, resolve_company_actor};

/// State required by AR routes.
pub struct ArApiState<R: ArRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static> {
    pub auth: Arc<dyn AuthBackend>,
    pub repo: Arc<R>,
    pub audit: Arc<A>,
}

impl<R: ArRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static> Clone
    for ArApiState<R, A>
{
    fn clone(&self) -> Self {
        Self {
            auth: Arc::clone(&self.auth),
            repo: Arc::clone(&self.repo),
            audit: Arc::clone(&self.audit),
        }
    }
}

/// Request to create a customer.
#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct CreateCustomerRequest {
    pub tax_code: String,
    pub name: String,
    pub credit_limit: String,
    pub payment_terms_days: i64,
}

/// Customer response DTO.
#[derive(Debug, Serialize, ts_rs::TS)]
pub struct CustomerDto {
    pub id: i64,
    pub tax_code: String,
    pub name: String,
    pub credit_limit: String,
    pub payment_terms_days: i64,
    pub active: bool,
}

impl From<Customer> for CustomerDto {
    fn from(c: Customer) -> Self {
        Self {
            id: c.id,
            tax_code: c.tax_code,
            name: c.name,
            credit_limit: c.credit_limit.as_decimal().to_string(),
            payment_terms_days: c.payment_terms_days,
            active: c.active,
        }
    }
}

/// Request to create a draft sales invoice.
#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct CreateInvoiceRequest {
    pub customer_id: i64,
    pub invoice_no: String,
    pub total_amount: String,
    pub due_date: String,
    #[serde(default)]
    pub deferred_3387: bool,
}

/// Request to void a sales invoice.
#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct VoidInvoiceRequest {
    pub reason: String,
}

/// Sales invoice response DTO.
#[derive(Debug, Serialize, ts_rs::TS)]
pub struct SalesInvoiceDto {
    pub id: i64,
    pub customer_id: i64,
    pub invoice_no: String,
    pub total_amount: String,
    pub outstanding_amount: String,
    pub due_date: String,
    pub recognition_mode: &'static str,
    pub status: &'static str,
}

impl From<SalesInvoice> for SalesInvoiceDto {
    fn from(i: SalesInvoice) -> Self {
        Self {
            id: i.id,
            customer_id: i.customer_id,
            invoice_no: i.invoice_no,
            total_amount: i.total_amount.as_decimal().to_string(),
            outstanding_amount: i.outstanding_amount.as_decimal().to_string(),
            due_date: i.due_date,
            recognition_mode: match i.recognition_mode {
                RevenueRecognitionMode::Immediate => "IMMEDIATE",
                RevenueRecognitionMode::Deferred3387 => "DEFERRED_3387",
            },
            status: match i.status {
                SalesInvoiceStatus::Draft => "DRAFT",
                SalesInvoiceStatus::Posted => "POSTED",
                SalesInvoiceStatus::Voided => "VOIDED",
            },
        }
    }
}

/// Aging query parameters.
#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct ArAgingQuery {
    pub as_of: String,
}

/// Aging row DTO.
#[derive(Debug, Serialize, ts_rs::TS)]
pub struct ArAgingDto {
    pub customer_id: i64,
    pub invoice_id: i64,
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

/// Mounts AR routes under `/api/v1/companies/{id}/ar/*`.
pub fn ar_router<R: ArRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    state: ArApiState<R, A>,
) -> Router {
    Router::new()
        .route(
            "/api/v1/companies/{id}/ar/customers",
            post(create_customer::<R, A>).get(list_customers::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/ar/invoices",
            post(create_invoice::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/ar/invoices/{inv_id}/post",
            post(post_invoice::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/ar/invoices/{inv_id}/void",
            post(void_invoice::<R, A>),
        )
        .route("/api/v1/companies/{id}/ar/aging", get(get_aging::<R, A>))
        .with_state(state)
}

async fn create_customer<
    R: ArRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
>(
    State(state): State<ArApiState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateCustomerRequest>,
) -> Result<(StatusCode, Json<CustomerDto>), ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor_ctx = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let role = actor_ctx.role;
    let limit = Money::parse_exact(&req.credit_limit)?;
    let svc = ArService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let cust = svc.create_customer(
        role,
        company_id,
        &req.tax_code,
        &req.name,
        limit,
        req.payment_terms_days,
    )?;
    Ok((StatusCode::CREATED, Json(cust.into())))
}

async fn list_customers<R: ArRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ArApiState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<Vec<CustomerDto>>, ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let list = state.repo.list_customers(company_id)?;
    Ok(Json(list.into_iter().map(Into::into).collect()))
}

async fn create_invoice<R: ArRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ArApiState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateInvoiceRequest>,
) -> Result<(StatusCode, Json<SalesInvoiceDto>), ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let total = Money::parse_exact(&req.total_amount)?;
    let mode = if req.deferred_3387 {
        RevenueRecognitionMode::Deferred3387
    } else {
        RevenueRecognitionMode::Immediate
    };
    let inv = state.repo.create_invoice_draft(
        company_id,
        req.customer_id,
        &req.invoice_no,
        total,
        &req.due_date,
        mode,
    )?;
    Ok((StatusCode::CREATED, Json(inv.into())))
}

async fn post_invoice<R: ArRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ArApiState<R, A>>,
    headers: HeaderMap,
    Path((company_id, inv_id)): Path<(CompanyId, i64)>,
) -> Result<Json<SalesInvoiceDto>, ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor_ctx = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let (actor, role) = (actor_ctx.user_id, actor_ctx.role);
    let svc = ArService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let updated = svc.post_invoice(actor, role, company_id, inv_id)?;
    Ok(Json(updated.into()))
}

async fn void_invoice<R: ArRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ArApiState<R, A>>,
    headers: HeaderMap,
    Path((company_id, inv_id)): Path<(CompanyId, i64)>,
    Json(req): Json<VoidInvoiceRequest>,
) -> Result<Json<SalesInvoiceDto>, ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor_ctx = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let (actor, role) = (actor_ctx.user_id, actor_ctx.role);
    let svc = ArService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let updated = svc.void_invoice(actor, role, company_id, inv_id, &req.reason)?;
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

async fn get_aging<R: ArRepo + Send + Sync + 'static, A: AuditSink + Send + Sync + 'static>(
    State(state): State<ArApiState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Query(q): Query<ArAgingQuery>,
) -> Result<Json<Vec<ArAgingDto>>, ApiError> {
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let as_of_days = parse_ymd_days(&q.as_of)
        .ok_or_else(|| app::AppError::Validation("as_of must be YYYY-MM-DD".into()))?;
    let svc = ArService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let rows = svc.aging(company_id, |due| {
        parse_ymd_days(due).map_or(0, |d| as_of_days - d)
    })?;
    Ok(Json(
        rows.into_iter()
            .map(|r| ArAgingDto {
                customer_id: r.customer_id,
                invoice_id: r.invoice_id,
                outstanding_amount: r.outstanding_amount.as_decimal().to_string(),
                bucket: bucket_str(r.bucket),
            })
            .collect(),
    ))
}
