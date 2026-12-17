//! HTTP interface crate: Axum router, DTOs, error mapping, and server-derived `Actor` extractor (`ADR-0003`).

pub mod ap;
pub mod ar;
pub mod audit_logs;
pub mod auth;
pub mod bank_reconcile;
pub mod cash;
pub mod close_practice;
pub mod documents;
pub mod einv;
pub mod error;
pub mod gl;
pub mod health;
pub mod inv_fa_cost;
pub mod master_data;
pub mod setup_reports;
pub mod tax_pay;

use std::sync::Arc;

use app::cash::CashUseCases;
use app::gl::GlUseCases;

use axum::Router;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::routing::{get, post};
use domain::UserId;

use crate::auth::AuthBackend;

pub use error::ApiError;

/// Server-derived authenticated actor stub (`ADR-0003`).
///
/// Always rejects with `401 Unauthorized` until `P1` session verification is wired.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Actor(pub UserId);

impl<S> FromRequestParts<S> for Actor
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Err(ApiError::unauthorized(
            "server session authentication not yet initialized (P1)",
        ))
    }
}

/// Builds the base Axum [`Router`] (`P0–P1` skeleton: `/health` only).
pub fn router() -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/ready", get(health::ready))
        .route("/metrics", get(health::metrics))
        .layer(axum::middleware::from_fn(health::request_id_middleware))
}

/// Builds the full Axum [`Router`] with `P1` auth and admin routes.
pub fn router_with_auth(auth: Arc<dyn AuthBackend>) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/ready", get(health::ready))
        .route("/metrics", get(health::metrics))
        .layer(axum::middleware::from_fn(health::request_id_middleware))
        .route("/api/v1/auth/bootstrap-status", get(auth::bootstrap_status))
        .route("/api/v1/auth/bootstrap", post(auth::bootstrap_admin))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/demo-login", post(auth::demo_login))
        .route(
            "/api/v1/auth/demo-switch-role",
            post(auth::demo_switch_role),
        )
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/auth/me", get(auth::me))
        .route(
            "/api/v1/admin/users",
            get(auth::list_users).post(auth::create_user),
        )
        .route(
            "/api/v1/admin/companies",
            get(auth::list_companies).post(auth::create_company),
        )
        .route(
            "/api/v1/admin/companies/{id}/backup",
            post(auth::backup_company),
        )
        .route(
            "/api/v1/admin/companies/{id}/health",
            get(auth::company_health),
        )
        .route(
            "/api/v1/regulatory/instruments",
            get(auth::list_legal_instruments),
        )
        .route(
            "/api/v1/regulatory/datasets",
            get(auth::list_regulatory_datasets),
        )
        .route(
            "/api/v1/regulatory/datasets/{id}/coa",
            get(auth::list_dataset_coa),
        )
        .route(
            "/api/v1/admin/users/{id}",
            axum::routing::patch(auth::update_user),
        )
        .route(
            "/api/v1/admin/assignments",
            post(auth::assign_company).delete(auth::revoke_assignment),
        )
        .route(
            "/api/v1/system/master-data",
            get(auth::list_system_master_data),
        )
        .with_state(auth)
}

/// Builds the full Axum [`Router`] with `P1` auth/admin routes and `P2` GL routes.
pub fn router_with_gl(auth: Arc<dyn AuthBackend>, gl: Arc<dyn GlUseCases>) -> Router {
    build_gl_router(auth, gl, None)
}

/// Builds the full Axum [`Router`] with `P1` auth/admin routes, `P2` GL routes, and trial-balance reporting.
pub fn router_with_gl_and_reports(
    auth: Arc<dyn AuthBackend>,
    gl: Arc<dyn GlUseCases>,
    trial_balance: Arc<dyn gl::TrialBalanceBackend>,
) -> Router {
    build_gl_router(auth, gl, Some(trial_balance))
}

/// Builds the full Axum [`Router`] with auth/admin, GL, trial-balance reporting, and Cash & Bank routes.
pub fn router_with_gl_reports_and_cash(
    auth: Arc<dyn AuthBackend>,
    gl: Arc<dyn GlUseCases>,
    trial_balance: Arc<dyn gl::TrialBalanceBackend>,
    cash: Arc<dyn CashUseCases>,
) -> Router {
    let cash_routes = cash::cash_router(auth.clone(), cash);
    build_gl_router(auth, gl, Some(trial_balance)).merge(cash_routes)
}

/// Builds the full Axum [`Router`] with auth/admin, GL, reports, Cash & Bank, and document intake.
pub fn router_with_gl_reports_cash_and_documents(
    auth: Arc<dyn AuthBackend>,
    gl: Arc<dyn GlUseCases>,
    trial_balance: Arc<dyn gl::TrialBalanceBackend>,
    cash: Arc<dyn CashUseCases>,
    extractor: Arc<dyn app::ports::DocumentTextExtractor>,
) -> Router {
    let doc_routes = documents::documents_router(auth.clone(), extractor);
    router_with_gl_reports_and_cash(auth, gl, trial_balance, cash).merge(doc_routes)
}

fn build_gl_router(
    auth: Arc<dyn AuthBackend>,
    gl: Arc<dyn GlUseCases>,
    trial_balance: Option<Arc<dyn gl::TrialBalanceBackend>>,
) -> Router {
    let gl_routes = Router::new()
        .route(
            "/api/v1/companies/{id}/vouchers",
            axum::routing::get(gl::list_vouchers).post(gl::create_draft),
        )
        .route(
            "/api/v1/companies/{id}/vouchers/{vid}/post",
            post(gl::post_voucher),
        )
        .route(
            "/api/v1/companies/{id}/vouchers/{vid}/void",
            post(gl::void_voucher),
        )
        .route(
            "/api/v1/companies/{id}/periods/{y}/{m}/close",
            post(gl::close_period),
        )
        .route(
            "/api/v1/companies/{id}/periods/{y}/{m}/reopen",
            post(gl::reopen_period),
        )
        .route(
            "/api/v1/companies/{id}/trial-balance",
            get(gl::get_trial_balance),
        )
        .with_state(gl::GlState {
            auth: auth.clone(),
            gl,
            trial_balance,
        });

    router_with_auth(auth).merge(gl_routes)
}
