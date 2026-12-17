//! HTTP routes and DTOs for company settings, opening balances, and `B 01-DN` / `B 02-DN` reports.

use app::ports::AuditSink;
use app::setup_reports::{
    AccountingRegime, B01DnSummary, B02DnSummary, B03DnSummary, CompanySettings, SetupReportsRepo,
    SetupReportsService, VatMethod,
};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use domain::ids::CompanyId;
use domain::inv::CostingMethod;
use domain::mig::OpeningBalanceLine;
use domain::money::Money;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::ApiError;
use crate::auth::{AuthBackend, extract_bearer_session, resolve_company_actor};

pub struct SetupReportsState<R, A> {
    pub auth: Arc<dyn AuthBackend>,
    pub repo: Arc<R>,
    pub audit: Arc<A>,
}

impl<R, A> Clone for SetupReportsState<R, A> {
    fn clone(&self) -> Self {
        Self {
            auth: Arc::clone(&self.auth),
            repo: Arc::clone(&self.repo),
            audit: Arc::clone(&self.audit),
        }
    }
}

#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct UpdateSettingsRequest {
    pub regime: String,
    pub costing_method: String,
    pub vat_method: String,
    pub fiscal_year_start_month: i64,
    #[serde(default)]
    pub company_name: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub director_name: String,
    #[serde(default)]
    pub chief_accountant_name: String,
    #[serde(default)]
    pub allow_negative_inventory: bool,
}

#[derive(Debug, Serialize, ts_rs::TS)]
pub struct CompanySettingsDto {
    pub regime: &'static str,
    pub costing_method: &'static str,
    pub vat_method: &'static str,
    pub fiscal_year_start_month: i64,
    pub company_name: String,
    pub address: String,
    pub director_name: String,
    pub chief_accountant_name: String,
    pub allow_negative_inventory: bool,
}

impl From<CompanySettings> for CompanySettingsDto {
    fn from(s: CompanySettings) -> Self {
        Self {
            regime: match s.regime {
                AccountingRegime::Tt99 => "TT99",
                AccountingRegime::Tt133 => "TT133",
            },
            costing_method: match s.costing_method {
                CostingMethod::Fifo => "FIFO",
                CostingMethod::WeightedAveragePerpetual => "WEIGHTED_AVG_PERPETUAL",
                CostingMethod::WeightedAverageMonthly => "WEIGHTED_AVG_MONTHLY",
                CostingMethod::SpecificIdentification => "SPECIFIC_ID",
            },
            vat_method: match s.vat_method {
                VatMethod::Deduction => "DEDUCTION",
                VatMethod::Direct => "DIRECT",
            },
            fiscal_year_start_month: s.fiscal_year_start_month,
            company_name: s.company_name,
            address: s.address,
            director_name: s.director_name,
            chief_accountant_name: s.chief_accountant_name,
            allow_negative_inventory: s.allow_negative_inventory,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
pub struct OpeningBalanceLineDto {
    pub account_code: String,
    pub debit: String,
    pub credit: String,
}

#[derive(Debug, Deserialize, ts_rs::TS)]
pub struct ImportOpeningBalancesRequest {
    pub cutover_date: String,
    pub lines: Vec<OpeningBalanceLineDto>,
}

#[derive(Debug, Serialize, ts_rs::TS)]
pub struct ImportOpeningBalancesResponse {
    pub total_tie_out: String,
}

#[derive(Debug, Serialize, ts_rs::TS)]
pub struct B01DnDto {
    pub total_assets: String,
    pub total_liabilities_and_equity: String,
}

impl From<B01DnSummary> for B01DnDto {
    fn from(s: B01DnSummary) -> Self {
        Self {
            total_assets: s.total_assets.as_decimal().to_string(),
            total_liabilities_and_equity: s.total_liabilities_and_equity.as_decimal().to_string(),
        }
    }
}

#[derive(Debug, Serialize, ts_rs::TS)]
pub struct B02DnDto {
    pub total_revenue: String,
    pub total_expense: String,
    pub net_profit: String,
}

impl From<B02DnSummary> for B02DnDto {
    fn from(s: B02DnSummary) -> Self {
        Self {
            total_revenue: s.total_revenue.as_decimal().to_string(),
            total_expense: s.total_expense.as_decimal().to_string(),
            net_profit: s.net_profit.as_decimal().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct B03DnDto {
    pub operating_inflow: String,
    pub operating_outflow: String,
    pub net_cash_flow: String,
    pub opening_cash: String,
    pub closing_cash: String,
}

impl From<B03DnSummary> for B03DnDto {
    fn from(s: B03DnSummary) -> Self {
        Self {
            operating_inflow: s.operating_inflow.as_decimal().to_string(),
            operating_outflow: s.operating_outflow.as_decimal().to_string(),
            net_cash_flow: s.net_cash_flow.as_decimal().to_string(),
            opening_cash: s.opening_cash.as_decimal().to_string(),
            closing_cash: s.closing_cash.as_decimal().to_string(),
        }
    }
}

pub fn setup_reports_router<R, A>(state: SetupReportsState<R, A>) -> Router
where
    R: SetupReportsRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    Router::new()
        .route(
            "/api/v1/companies/{id}/settings",
            put(update_settings::<R, A>).get(get_settings::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/opening-balances",
            post(import_opening_balances::<R, A>).get(get_opening_balances::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/reports/b01-dn",
            get(get_b01_dn::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/reports/b02-dn",
            get(get_b02_dn::<R, A>),
        )
        .route(
            "/api/v1/companies/{id}/reports/b03-dn",
            get(get_b03_dn::<R, A>),
        )
        .with_state(state)
}

async fn update_settings<R, A>(
    State(state): State<SetupReportsState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<UpdateSettingsRequest>,
) -> Result<Json<CompanySettingsDto>, ApiError>
where
    R: SetupReportsRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let settings = CompanySettings {
        company_id,
        regime: if req.regime == "TT133" {
            AccountingRegime::Tt133
        } else {
            AccountingRegime::Tt99
        },
        costing_method: match req.costing_method.as_str() {
            "FIFO" => CostingMethod::Fifo,
            "WEIGHTED_AVG_PERPETUAL" => CostingMethod::WeightedAveragePerpetual,
            "SPECIFIC_ID" => CostingMethod::SpecificIdentification,
            _ => CostingMethod::WeightedAverageMonthly,
        },
        vat_method: if req.vat_method == "DIRECT" {
            VatMethod::Direct
        } else {
            VatMethod::Deduction
        },
        fiscal_year_start_month: req.fiscal_year_start_month,
        company_name: req.company_name,
        address: req.address,
        director_name: req.director_name,
        chief_accountant_name: req.chief_accountant_name,
        allow_negative_inventory: req.allow_negative_inventory,
    };
    let svc = SetupReportsService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let saved = svc.update_settings(actor.user_id, actor.role, &settings)?;
    Ok(Json(saved.into()))
}

async fn get_settings<R, A>(
    State(state): State<SetupReportsState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<CompanySettingsDto>, ApiError>
where
    R: SetupReportsRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let s = state.repo.get_settings(company_id)?;
    Ok(Json(s.into()))
}

async fn import_opening_balances<R, A>(
    State(state): State<SetupReportsState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<ImportOpeningBalancesRequest>,
) -> Result<(StatusCode, Json<ImportOpeningBalancesResponse>), ApiError>
where
    R: SetupReportsRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let mut lines = Vec::with_capacity(req.lines.len());
    for l in req.lines {
        lines.push(OpeningBalanceLine {
            account_code: l.account_code,
            debit: Money::parse_exact(&l.debit)?,
            credit: Money::parse_exact(&l.credit)?,
        });
    }
    let svc = SetupReportsService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let total = svc.import_opening_balances(
        actor.user_id,
        actor.role,
        company_id,
        &req.cutover_date,
        &lines,
    )?;
    Ok((
        StatusCode::CREATED,
        Json(ImportOpeningBalancesResponse {
            total_tie_out: total.as_decimal().to_string(),
        }),
    ))
}

async fn get_b01_dn<R, A>(
    State(state): State<SetupReportsState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<B01DnDto>, ApiError>
where
    R: SetupReportsRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = SetupReportsService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    Ok(Json(svc.b01_dn(company_id)?.into()))
}

async fn get_b02_dn<R, A>(
    State(state): State<SetupReportsState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<B02DnDto>, ApiError>
where
    R: SetupReportsRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = SetupReportsService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    Ok(Json(svc.b02_dn(company_id)?.into()))
}

async fn get_b03_dn<R, A>(
    State(state): State<SetupReportsState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<B03DnDto>, ApiError>
where
    R: SetupReportsRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = SetupReportsService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    Ok(Json(svc.b03_dn(company_id)?.into()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpeningBalancesStateDto {
    pub cutover_date: String,
    pub is_locked: bool,
    pub lines: Vec<OpeningBalanceLineDto>,
}

async fn get_opening_balances<R, A>(
    State(state): State<SetupReportsState<R, A>>,
    headers: HeaderMap,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<OpeningBalancesStateDto>, ApiError>
where
    R: SetupReportsRepo + Send + Sync + 'static,
    A: AuditSink + Send + Sync + 'static,
{
    let session = extract_bearer_session(&headers, state.auth.as_ref())?;
    let _ = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let svc = SetupReportsService {
        repo: state.repo.as_ref(),
        audit: state.audit.as_ref(),
    };
    let st = svc.get_opening_balances(company_id)?;
    Ok(Json(OpeningBalancesStateDto {
        cutover_date: st.cutover_date,
        is_locked: st.is_locked,
        lines: st
            .lines
            .into_iter()
            .map(|l| OpeningBalanceLineDto {
                account_code: l.account_code,
                debit: l.debit.as_decimal().to_string(),
                credit: l.credit.as_decimal().to_string(),
            })
            .collect(),
    }))
}
