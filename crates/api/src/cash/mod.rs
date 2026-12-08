//! Cash & Bank (`CASH`) HTTP routes, DTOs, and handlers (`SPEC-CASH-001`).

pub mod dto;
pub mod handlers;

use std::sync::Arc;

use app::cash::CashUseCases;
use axum::Router;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::routing::{get, post};

use crate::ApiError;
use crate::auth::{AuthBackend, SessionContext, extract_bearer_session};

pub use dto::{
    BankAccountResponse, BankStatementImportResponse, BankStatementLineRequest,
    BankStatementLineResponse, CashBalanceQuery, CashBalanceResponse, CashVoucherResponse,
    CreateBankAccountRequest, CreateCashDraftRequest, ImportBankStatementsRequest,
    StatementMatchResponse, VoidCashVoucherRequest,
};
pub use handlers::{
    create_bank_account, create_cash_draft, get_cash_balance, import_bank_statements,
    list_bank_accounts, post_cash_voucher, void_cash_voucher,
};

/// Shared state for Cash & Bank HTTP routes.
#[derive(Clone)]
pub struct CashState {
    /// Server-side session/auth backend.
    pub auth: Arc<dyn AuthBackend>,
    /// Cash & Bank use-case facade.
    pub cash: Arc<dyn CashUseCases>,
}

/// Extractor requiring a valid `Authorization: Bearer <token>` session under [`CashState`].
#[derive(Debug, Clone)]
pub struct CashSession(pub SessionContext);

impl FromRequestParts<CashState> for CashSession {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &CashState,
    ) -> Result<Self, Self::Rejection> {
        let ctx = extract_bearer_session(&parts.headers, state.auth.as_ref())?;
        Ok(Self(ctx))
    }
}

/// Builds the Axum [`Router`] for all `/api/v1/companies/{id}/cash/*` routes.
pub fn cash_router(auth: Arc<dyn AuthBackend>, cash: Arc<dyn CashUseCases>) -> Router {
    Router::new()
        .route(
            "/api/v1/companies/{id}/cash/bank-accounts",
            post(handlers::create_bank_account).get(handlers::list_bank_accounts),
        )
        .route(
            "/api/v1/companies/{id}/cash/balance",
            get(handlers::get_cash_balance),
        )
        .route(
            "/api/v1/companies/{id}/cash/vouchers",
            post(handlers::create_cash_draft),
        )
        .route(
            "/api/v1/companies/{id}/cash/vouchers/{vid}/post",
            post(handlers::post_cash_voucher),
        )
        .route(
            "/api/v1/companies/{id}/cash/vouchers/{vid}/void",
            post(handlers::void_cash_voucher),
        )
        .route(
            "/api/v1/companies/{id}/cash/bank-statements/import",
            post(handlers::import_bank_statements),
        )
        .with_state(CashState { auth, cash })
}
