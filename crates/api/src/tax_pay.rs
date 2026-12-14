//! HTTP routes and DTOs for `TAX` & `PAY` (`SPEC-TAX-001`, `SPEC-PAY-001`).

use app::ports::AuditSink;
use app::tax_pay::{PayRepo, PayRun, PayService, TaxRepo, TaxReturn, TaxReturnStatus, TaxService};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use domain::ids::CompanyId;
use domain::money::Money;
use domain::tax::CitTier;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::ApiError;
use crate::auth::{AuthBackend, extract_bearer_session, resolve_company_actor};

pub struct TaxPayState<R, A> {
    pub auth: Arc<dyn AuthBackend>,
    pub repo: Arc<R>,
    pub audit: Arc<A>,
}

impl<R, A> Clone for TaxPayState<R, A> {
    fn clone(&self) -> Self {
        Self {
            auth: Arc::clone(&self.auth),
            repo: Arc::clone(&self.repo),
            audit: Arc::clone(&self.audit),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateCitReturnRequest {
    pub period_ym: String,
    pub taxable_income: String,
    pub tier: String,
}

#[derive(Debug, Serialize)]
pub struct TaxReturnDto {
    pub id: i64,
    pub period_ym: String,
    pub tax_payable: String,
    pub status: &'static str,
}

impl From<TaxReturn> for TaxReturnDto {
    fn from(r: TaxReturn) -> Self {
        Self {
            id: r.id,
            period_ym: r.period_ym,
            tax_payable: r.tax_payable.as_decimal().to_string(),
            status: match r.status {
                TaxReturnStatus::Draft => "DRAFT",
                TaxReturnStatus::ReadyToSign => "READY_TO_SIGN",
                TaxReturnStatus::Filed => "FILED",
            },
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct RunPayrollRequest {
    pub period_ym: String,
    pub gross_total: String,
    pub taxable_income: String,
}

#[derive(Debug, Serialize)]
pub struct PayRunDto {
    pub id: i64,
    pub period_ym: String,
    pub employee_ins_total: String,
    pub employer_ins_total: String,
    pub pit_total: String,
}

impl From<PayRun> for PayRunDto {
    fn from(p: PayRun) -> Self {
        Self {
            id: p.id,
            period_ym: p.period_ym,
            employee_ins_total: p.employee_ins_total.as_decimal().to_string(),
            employer_ins_total: p.employer_ins_total.as_decimal().to_string(),
            pit_total: p.pit_total.as_decimal().to_string(),
        }
    }
}

pub fn tax_pay_router<R, A>(state: TaxPayState<R, A>) -> Router
where
    R: TaxRepo + PayRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/api/v1/companies/{id}/tax/returns",
            post(create_cit_return::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/tax/returns/{ret_id}/ready-to-sign",
            post(mark_ready::<R, A>),
        )
        .route("/api/v1/companies/{id}/pay/runs", post(run_payroll::<R, A>))
        .route(
            "/api/v1/companies/{id}/pay/runs/{period_ym}",
            get(get_pay_run::<R, A>),
        )
        .with_state(state)
}

async fn create_cit_return<R, A>(
    State(state): State<TaxPayState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateCitReturnRequest>,
) -> Result<(StatusCode, Json<TaxReturnDto>), ApiError>
where
    R: TaxRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let tier = match req.tier.as_str() {
        "15" => CitTier::Micro15,
        "17" => CitTier::Small17,
        _ => CitTier::Standard20,
    };
    let svc = TaxService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let ret = svc.create_cit_return(
        actor.user_id,
        actor.role,
        company_id,
        &req.period_ym,
        Money::parse_exact(&req.taxable_income)?,
        tier,
    )?;
    Ok((StatusCode::CREATED, Json(ret.into())))
}

async fn mark_ready<R, A>(
    State(state): State<TaxPayState<R, A>>,
    headers: HeaderMap,
    Path((company_id, ret_id)): Path<(CompanyId, i64)>,
) -> Result<Json<TaxReturnDto>, ApiError>
where
    R: TaxRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = TaxService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let ret = svc.mark_ready_to_sign(actor.user_id, actor.role, company_id, ret_id)?;
    Ok(Json(ret.into()))
}

async fn run_payroll<R, A>(
    State(state): State<TaxPayState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<RunPayrollRequest>,
) -> Result<(StatusCode, Json<PayRunDto>), ApiError>
where
    R: PayRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = PayService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let run = svc.run_payroll(
        actor.user_id,
        actor.role,
        company_id,
        &req.period_ym,
        Money::parse_exact(&req.gross_total)?,
        Money::parse_exact(&req.taxable_income)?,
    )?;
    Ok((StatusCode::CREATED, Json(run.into())))
}

async fn get_pay_run<R, A>(
    State(state): State<TaxPayState<R, A>>,
    headers: HeaderMap,
    Path((company_id, period_ym)): Path<(CompanyId, String)>,
) -> Result<Json<PayRunDto>, ApiError>
where
    R: PayRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let run = state.repo.get_pay_run(company_id, &period_ym)?;
    Ok(Json(run.into()))
}
