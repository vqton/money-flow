//! HTTP routes and DTOs for `CLOSE` & `PRACTICE` (`SPEC-CLOSE-001`, `SPEC-PRAC-001`).

use app::close_practice::{
    CloseRepo, CloseRun, CloseService, PracticeRepo, PracticeService, PracticeTask, TaskStatus,
};
use app::ports::AuditSink;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::post;
use axum::{Json, Router};
use domain::ids::CompanyId;
use domain::money::Money;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::ApiError;
use crate::auth::{AuthBackend, extract_bearer_session, resolve_company_actor};

pub struct ClosePracticeState<R, A> {
    pub auth: Arc<dyn AuthBackend>,
    pub repo: Arc<R>,
    pub audit: Arc<A>,
}

impl<R, A> Clone for ClosePracticeState<R, A> {
    fn clone(&self) -> Self {
        Self {
            auth: Arc::clone(&self.auth),
            repo: Arc::clone(&self.repo),
            audit: Arc::clone(&self.audit),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ExecuteCloseRequest {
    pub period_ym: String,
    pub total_revenue: String,
    pub total_expense: String,
}

#[derive(Debug, Serialize)]
pub struct CloseRunDto {
    pub id: i64,
    pub period_ym: String,
    pub net_profit_421: String,
}

impl From<CloseRun> for CloseRunDto {
    fn from(r: CloseRun) -> Self {
        Self {
            id: r.id,
            period_ym: r.period_ym,
            net_profit_421: r.net_profit_421.as_decimal().to_string(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreatePracticeTaskRequest {
    pub title: String,
    #[serde(default)]
    pub aml_flagged: bool,
}

#[derive(Debug, Serialize)]
pub struct PracticeTaskDto {
    pub id: i64,
    pub title: String,
    pub aml_flagged: bool,
    pub status: &'static str,
}

impl From<PracticeTask> for PracticeTaskDto {
    fn from(t: PracticeTask) -> Self {
        Self {
            id: t.id,
            title: t.title,
            aml_flagged: t.aml_flagged,
            status: match t.status {
                TaskStatus::Open => "OPEN",
                TaskStatus::InProgress => "IN_PROGRESS",
                TaskStatus::Done => "DONE",
            },
        }
    }
}

pub fn close_practice_router<R, A>(state: ClosePracticeState<R, A>) -> Router
where
    R: CloseRepo + PracticeRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/api/v1/companies/{id}/close/runs",
            post(execute_close::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/practice/tasks",
            post(create_task::<R, A>).get(list_tasks::<R, A>),
        )
        .with_state(state)
}

async fn execute_close<R, A>(
    State(state): State<ClosePracticeState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<ExecuteCloseRequest>,
) -> Result<(StatusCode, Json<CloseRunDto>), ApiError>
where
    R: CloseRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = CloseService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let run = svc.execute_close(
        actor.user_id,
        actor.role,
        company_id,
        &req.period_ym,
        Money::parse_exact(&req.total_revenue)?,
        Money::parse_exact(&req.total_expense)?,
    )?;
    Ok((StatusCode::CREATED, Json(run.into())))
}

async fn create_task<R, A>(
    State(state): State<ClosePracticeState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreatePracticeTaskRequest>,
) -> Result<(StatusCode, Json<PracticeTaskDto>), ApiError>
where
    R: PracticeRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = PracticeService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let task = svc.create_task(
        actor.user_id,
        actor.role,
        company_id,
        &req.title,
        req.aml_flagged,
    )?;
    Ok((StatusCode::CREATED, Json(task.into())))
}

async fn list_tasks<R, A>(
    State(state): State<ClosePracticeState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<Vec<PracticeTaskDto>>, ApiError>
where
    R: PracticeRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let list = state.repo.list_tasks(company_id)?;
    Ok(Json(list.into_iter().map(Into::into).collect()))
}
