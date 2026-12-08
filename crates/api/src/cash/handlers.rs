//! Axum HTTP handlers for Cash & Bank (`CASH`) routes (`SPEC-CASH-001`).

use std::str::FromStr;

use app::AppError;
use app::cash::{
    BankStatementLineInput, CreateBankAccountInput, CreateCashDraftInput,
    ImportBankStatementsInput, PostCashVoucherInput, VoidCashVoucherInput,
};
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use domain::cash::CashVoucherKind;
use domain::{CashVoucherId, CompanyId, Money};

use crate::ApiError;
use crate::auth::resolve_company_actor;
use crate::cash::dto::{
    BankAccountResponse, BankStatementImportResponse, CashBalanceQuery, CashBalanceResponse,
    CashVoucherResponse, CreateBankAccountRequest, CreateCashDraftRequest,
    ImportBankStatementsRequest, VoidCashVoucherRequest,
};
use crate::cash::{CashSession, CashState};

/// `POST /api/v1/companies/{id}/cash/bank-accounts`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC, validation, conflict, or storage failures.
pub async fn create_bank_account(
    State(state): State<CashState>,
    CashSession(session): CashSession,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateBankAccountRequest>,
) -> Result<(StatusCode, Json<BankAccountResponse>), ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let overdraft_limit = match req.overdraft_limit.as_deref() {
        Some(raw) => Money::parse_exact(raw)?,
        None => Money::ZERO,
    };
    let out = state.cash.create_bank_account(
        actor,
        CreateBankAccountInput {
            bank_acc_no: req.bank_acc_no,
            bank_name: req.bank_name,
            currency_code: req.currency_code.unwrap_or_else(|| "VND".to_owned()),
            gl_account_code: req.gl_account_code,
            overdraft_limit,
        },
    )?;
    Ok((StatusCode::CREATED, Json(out.into())))
}

/// `GET /api/v1/companies/{id}/cash/bank-accounts`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC, not-found, or storage failures.
pub async fn list_bank_accounts(
    State(state): State<CashState>,
    CashSession(session): CashSession,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<Vec<BankAccountResponse>>, ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let accounts = state.cash.list_bank_accounts(actor)?;
    Ok(Json(accounts.into_iter().map(Into::into).collect()))
}

/// `GET /api/v1/companies/{id}/cash/balance?account_code=...`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC, validation, not-found, or storage failures.
pub async fn get_cash_balance(
    State(state): State<CashState>,
    CashSession(session): CashSession,
    Path(company_id): Path<CompanyId>,
    Query(query): Query<CashBalanceQuery>,
) -> Result<Json<CashBalanceResponse>, ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let out = state.cash.get_cash_balance(actor, &query.account_code)?;
    Ok(Json(out.into()))
}

/// `POST /api/v1/companies/{id}/cash/vouchers`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC, validation, conflict, domain, or storage failures.
pub async fn create_cash_draft(
    State(state): State<CashState>,
    CashSession(session): CashSession,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateCashDraftRequest>,
) -> Result<(StatusCode, Json<CashVoucherResponse>), ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let kind = CashVoucherKind::from_str(&req.kind).map_err(|_| {
        AppError::Validation(format!(
            "invalid cash voucher kind '{}'; expected PT, PC, BC, or BN",
            req.kind
        ))
    })?;
    let orig_amount = Money::parse_exact(&req.orig_amount)?;
    let fx_rate = match req.fx_rate.as_deref() {
        Some(raw) => Money::parse_exact(raw)?,
        None => Money::parse_exact("1")?,
    };
    let out = state.cash.create_cash_draft(
        actor,
        CreateCashDraftInput {
            kind,
            bank_account_id: req.bank_account_id,
            cash_account_code: req.cash_account_code,
            counterpart_account_code: req.counterpart_account_code,
            currency_code: req.currency_code.unwrap_or_else(|| "VND".to_owned()),
            orig_amount,
            fx_rate,
            posting_date: req.posting_date,
            description: req.description,
            supplier_tax_code: req.supplier_tax_code,
            invoice_ref: req.invoice_ref,
        },
    )?;
    Ok((StatusCode::CREATED, Json(out.into())))
}

/// `POST /api/v1/companies/{id}/cash/vouchers/{vid}/post`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC/SoD, period-lock, negative-cash, conflict, or storage failures.
pub async fn post_cash_voucher(
    State(state): State<CashState>,
    CashSession(session): CashSession,
    Path((company_id, cash_voucher_id)): Path<(CompanyId, CashVoucherId)>,
) -> Result<Json<CashVoucherResponse>, ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let out = state
        .cash
        .post_cash_voucher(actor, PostCashVoucherInput { cash_voucher_id })?;
    Ok(Json(out.into()))
}

/// `POST /api/v1/companies/{id}/cash/vouchers/{vid}/void`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC/SoD, period-lock, conflict, validation, or storage failures.
pub async fn void_cash_voucher(
    State(state): State<CashState>,
    CashSession(session): CashSession,
    Path((company_id, cash_voucher_id)): Path<(CompanyId, CashVoucherId)>,
    Json(req): Json<VoidCashVoucherRequest>,
) -> Result<Json<CashVoucherResponse>, ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let out = state.cash.void_cash_voucher(
        actor,
        VoidCashVoucherInput {
            cash_voucher_id,
            reason: req.reason,
        },
    )?;
    Ok(Json(out.into()))
}

/// `POST /api/v1/companies/{id}/cash/bank-statements/import`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC, validation, not-found, or storage failures.
pub async fn import_bank_statements(
    State(state): State<CashState>,
    CashSession(session): CashSession,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<ImportBankStatementsRequest>,
) -> Result<Json<BankStatementImportResponse>, ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let mut lines = Vec::with_capacity(req.lines.len());
    for line in req.lines {
        let amount = Money::parse_exact(&line.amount)?;
        lines.push(BankStatementLineInput {
            tx_date: line.tx_date,
            is_credit: line.is_credit,
            amount,
            description: line.description,
            reference: line.reference,
        });
    }
    let out = state.cash.import_bank_statements(
        actor,
        ImportBankStatementsInput {
            bank_account_id: req.bank_account_id,
            lines,
        },
    )?;
    Ok(Json(out.into()))
}
