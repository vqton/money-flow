//! HTTP routes and DTOs for `EINV` (`SPEC-EINV-001`).

use app::einv::{EInvRepo, EInvService, EInvoice};
use app::ports::AuditSink;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use domain::einv::EInvoiceStatus;
use domain::ids::CompanyId;
use domain::money::Money;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::ApiError;
use crate::auth::{AuthBackend, extract_bearer_session, resolve_company_actor};

pub struct EInvState<R, A> {
    pub auth: Arc<dyn AuthBackend>,
    pub repo: Arc<R>,
    pub audit: Arc<A>,
}

impl<R, A> Clone for EInvState<R, A> {
    fn clone(&self) -> Self {
        Self {
            auth: Arc::clone(&self.auth),
            repo: Arc::clone(&self.repo),
            audit: Arc::clone(&self.audit),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct IssueEInvoiceRequest {
    pub symbol: String,
    pub invoice_no: String,
    pub total_amount: String,
    pub idempotency_key: String,
    #[serde(default = "default_true")]
    pub is_online: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize)]
pub struct EInvoiceDto {
    pub id: i64,
    pub symbol: String,
    pub invoice_no: String,
    pub total_amount: String,
    pub status: &'static str,
}

impl From<EInvoice> for EInvoiceDto {
    fn from(i: EInvoice) -> Self {
        Self {
            id: i.id,
            symbol: i.symbol,
            invoice_no: i.invoice_no,
            total_amount: i.total_amount.as_decimal().to_string(),
            status: match i.status {
                EInvoiceStatus::Draft => "DRAFT",
                EInvoiceStatus::Issued => "ISSUED",
                EInvoiceStatus::Adjusted => "ADJUSTED",
                EInvoiceStatus::Cancelled => "CANCELLED",
            },
        }
    }
}

pub fn einv_router<R, A>(state: EInvState<R, A>) -> Router
where
    R: EInvRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/api/v1/companies/{id}/einv/invoices",
            post(issue_invoice::<R, A>).get(list_invoices::<R, A>),
        )
        .with_state(state)
}

async fn issue_invoice<R, A>(
    State(state): State<EInvState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<IssueEInvoiceRequest>,
) -> Result<(StatusCode, Json<EInvoiceDto>), ApiError>
where
    R: EInvRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = EInvService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let inv = svc.issue(
        actor.user_id,
        actor.role,
        company_id,
        req.is_online,
        &req.symbol,
        &req.invoice_no,
        Money::parse_exact(&req.total_amount)?,
        &req.idempotency_key,
    )?;
    Ok((StatusCode::CREATED, Json(inv.into())))
}

async fn list_invoices<R, A>(
    State(state): State<EInvState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<Vec<EInvoiceDto>>, ApiError>
where
    R: EInvRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let list = state.repo.list_invoices(company_id)?;
    Ok(Json(list.into_iter().map(Into::into).collect()))
}
