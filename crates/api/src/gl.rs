//! General Ledger (`GL`) HTTP routes and DTOs (`SPEC-GL-001`).

use std::sync::Arc;

use app::gl::{
    ClosePeriodInput, CreateDraftInput, CreateDraftLineInput, GlUseCases, PeriodOutput,
    PostVoucherInput, ReopenPeriodInput, StoredVoucherLine, VoidVoucherInput, VoucherOutput,
};
use axum::Json;
use axum::extract::{FromRequestParts, Path, Query, State};
use axum::http::StatusCode;
use axum::http::request::Parts;
use domain::gl::VoucherStatus;
use domain::{CompanyId, Money, UserId, VoucherId};
use serde::{Deserialize, Serialize};

use crate::ApiError;
use crate::auth::{AuthBackend, SessionContext, extract_bearer_session, resolve_company_actor};

/// Shared state for GL HTTP routes.
#[derive(Clone)]
pub struct GlState {
    /// Server-side session/auth backend.
    pub auth: Arc<dyn AuthBackend>,
    /// General Ledger use-case facade.
    pub gl: Arc<dyn GlUseCases>,
    /// Optional trial-balance read backend.
    pub trial_balance: Option<Arc<dyn TrialBalanceBackend>>,
}

/// Summary row for `GET /api/v1/companies/{id}/vouchers`.
#[derive(Debug, Clone, Serialize)]
pub struct VoucherSummaryDto {
    /// Voucher ID.
    pub id: i64,
    /// Assigned voucher number (`None` for drafts).
    pub voucher_no: Option<String>,
    /// Voucher date (`YYYY-MM-DD`).
    pub voucher_date: String,
    /// Header description.
    pub description: String,
    /// Lifecycle status (`DRAFT`, `POSTED`, `VOIDED`).
    pub status: String,
    /// Total debit amount.
    pub total_debit: String,
    /// Total credit amount.
    pub total_credit: String,
}

/// Read-only backend port for `GET /api/v1/companies/{id}/trial-balance`.
pub trait TrialBalanceBackend: Send + Sync {
    /// Returns the trial balance rows for `company_id` in `(year, month)`.
    fn trial_balance(
        &self,
        company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<Vec<domain::gl::trial_balance::TrialBalanceRow>, app::error::AppError>;

    /// Lists GL vouchers for `company_id`.
    fn list_vouchers(
        &self,
        _company_id: CompanyId,
    ) -> Result<Vec<VoucherSummaryDto>, app::error::AppError> {
        Ok(Vec::new())
    }
}

/// Extractor requiring a valid `Authorization: Bearer <token>` session under [`GlState`].
#[derive(Debug, Clone)]
pub struct GlSession(pub SessionContext);

impl FromRequestParts<GlState> for GlSession {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &GlState,
    ) -> Result<Self, Self::Rejection> {
        let ctx = extract_bearer_session(&parts.headers, state.auth.as_ref())?;
        Ok(Self(ctx))
    }
}

/// Single line payload for `POST /api/v1/companies/{id}/vouchers`.
#[derive(Debug, Deserialize)]
pub struct CreateDraftLineRequest {
    /// Chart of Accounts code (e.g., `"1111"`).
    pub account_code: String,
    /// ISO 4217 currency code (defaults to `"VND"`).
    pub currency_code: Option<String>,
    /// Original transaction-currency amount (defaults to `debit + credit` when omitted).
    pub orig_amount: Option<String>,
    /// Translation FX rate (defaults to `"1"`).
    pub fx_rate: Option<String>,
    /// Translated debit amount in functional currency (`VND`).
    pub debit: String,
    /// Translated credit amount in functional currency (`VND`).
    pub credit: String,
    /// Optional department analytic dimension.
    pub dim_dept: Option<String>,
    /// Optional project analytic dimension.
    pub dim_project: Option<String>,
    /// Optional intra-company branch identifier.
    pub branch_id: Option<String>,
}

/// Request payload for `POST /api/v1/companies/{id}/vouchers`.
#[derive(Debug, Deserialize)]
pub struct CreateDraftRequest {
    /// Voucher type code (e.g., `"PKT"`).
    pub voucher_type: String,
    /// Posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Human-readable voucher description.
    pub description: String,
    /// Intra-company elimination flag (defaults to `false`).
    #[serde(default)]
    pub intercompany: bool,
    /// Debit and credit voucher lines.
    pub lines: Vec<CreateDraftLineRequest>,
}

/// Request payload for `POST /api/v1/companies/{id}/vouchers/{vid}/void`.
#[derive(Debug, Deserialize)]
pub struct VoidVoucherRequest {
    /// Mandatory non-empty void reason.
    pub reason: String,
}

/// Request payload for `POST /api/v1/companies/{id}/periods/{y}/{m}/reopen`.
#[derive(Debug, Deserialize)]
pub struct ReopenPeriodRequest {
    /// Mandatory non-empty reopen reason.
    pub reason: String,
}

/// Persisted voucher line response DTO.
#[derive(Debug, Serialize)]
pub struct VoucherLineResponse {
    /// 1-based line number.
    pub line_no: u32,
    /// Chart of Accounts code.
    pub account_code: String,
    /// ISO 4217 currency code.
    pub currency_code: String,
    /// Original transaction-currency amount.
    pub orig_amount: String,
    /// Translation FX rate.
    pub fx_rate: String,
    /// Translated debit amount (`VND`).
    pub debit: String,
    /// Translated credit amount (`VND`).
    pub credit: String,
    /// Optional department analytic dimension.
    pub dim_dept: Option<String>,
    /// Optional project analytic dimension.
    pub dim_project: Option<String>,
    /// Optional intra-company branch identifier.
    pub branch_id: Option<String>,
}

impl From<StoredVoucherLine> for VoucherLineResponse {
    fn from(line: StoredVoucherLine) -> Self {
        Self {
            line_no: line.line_no,
            account_code: line.account_code,
            currency_code: line.currency_code,
            orig_amount: line.orig_amount.to_string(),
            fx_rate: line.fx_rate.to_string(),
            debit: line.debit.to_string(),
            credit: line.credit.to_string(),
            dim_dept: line.dim_dept,
            dim_project: line.dim_project,
            branch_id: line.branch_id,
        }
    }
}

/// Voucher response DTO returned by draft, post, and void endpoints.
#[derive(Debug, Serialize)]
pub struct VoucherResponse {
    /// Server-assigned voucher UUID.
    pub id: VoucherId,
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Normalized uppercase voucher type code.
    pub voucher_type: String,
    /// Period calendar year.
    pub period_year: i32,
    /// Period calendar month (`1..=12`).
    pub period_month: u8,
    /// Posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Voucher description.
    pub description: String,
    /// Current lifecycle status (`DRAFT`, `POSTED`, `VOIDED`).
    pub status: String,
    /// Balanced functional total amount (`VND`).
    pub total_amount: String,
    /// Intra-company elimination flag.
    pub intercompany: bool,
    /// Server-derived creator (`UserId`).
    pub maker_id: UserId,
    /// Server-derived poster/approver (`UserId`).
    pub checker_id: Option<UserId>,
    /// Server-derived voider (`UserId`).
    pub voided_by: Option<UserId>,
    /// Server UTC RFC-3339 creation timestamp.
    pub created_at: String,
    /// Server UTC RFC-3339 posting timestamp.
    pub posted_at: Option<String>,
    /// Server UTC RFC-3339 voiding timestamp.
    pub voided_at: Option<String>,
    /// Persisted voucher lines ordered by `line_no`.
    pub lines: Vec<VoucherLineResponse>,
}

impl From<VoucherOutput> for VoucherResponse {
    fn from(out: VoucherOutput) -> Self {
        Self {
            id: out.id,
            company_id: out.company_id,
            voucher_type: out.voucher_type,
            period_year: out.period_year,
            period_month: out.period_month,
            posting_date: out.posting_date,
            description: out.description,
            status: match out.status {
                VoucherStatus::Draft => "DRAFT".to_owned(),
                VoucherStatus::Posted { .. } => "POSTED".to_owned(),
                VoucherStatus::Voided { .. } => "VOIDED".to_owned(),
            },
            total_amount: out.total_amount.to_string(),
            intercompany: out.intercompany,
            maker_id: out.maker_id,
            checker_id: out.checker_id,
            voided_by: out.voided_by,
            created_at: out.created_at,
            posted_at: out.posted_at,
            voided_at: out.voided_at,
            lines: out.lines.into_iter().map(Into::into).collect(),
        }
    }
}

/// Period response DTO returned by close and reopen endpoints.
#[derive(Debug, Serialize)]
pub struct PeriodResponse {
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Period calendar year.
    pub year: i32,
    /// Period calendar month (`1..=12`).
    pub month: u8,
    /// Whether the period is locked against posting/voiding.
    pub is_closed: bool,
    /// Server-derived user who closed the period.
    pub closed_by: Option<UserId>,
    /// Server UTC RFC-3339 timestamp when closed.
    pub closed_at: Option<String>,
}

impl From<PeriodOutput> for PeriodResponse {
    fn from(out: PeriodOutput) -> Self {
        Self {
            company_id: out.company_id,
            year: out.year,
            month: out.month,
            is_closed: out.is_closed,
            closed_by: out.closed_by,
            closed_at: out.closed_at,
        }
    }
}

/// `GET /api/v1/companies/{id}/vouchers`
pub async fn list_vouchers(
    State(state): State<GlState>,
    GlSession(session): GlSession,
    Path(company_id): Path<CompanyId>,
) -> Result<Json<Vec<VoucherSummaryDto>>, ApiError> {
    let _actor = resolve_company_actor(state.auth.as_ref(), &session, company_id.clone())?;
    let Some(tb) = &state.trial_balance else {
        return Ok(Json(Vec::new()));
    };
    let rows = tb.list_vouchers(company_id)?;
    Ok(Json(rows))
}

/// `POST /api/v1/companies/{id}/vouchers`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, validation, domain, or storage failures.
pub async fn create_draft(
    State(state): State<GlState>,
    GlSession(session): GlSession,
    Path(company_id): Path<CompanyId>,
    Json(req): Json<CreateDraftRequest>,
) -> Result<(StatusCode, Json<VoucherResponse>), ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let mut lines = Vec::with_capacity(req.lines.len());
    for line in req.lines {
        let debit = Money::parse_exact(&line.debit)?;
        let credit = Money::parse_exact(&line.credit)?;
        let fx_rate = match line.fx_rate.as_deref() {
            Some(raw) => Money::parse_exact(raw)?,
            None => Money::parse_exact("1")?,
        };
        let orig_amount = match line.orig_amount.as_deref() {
            Some(raw) => Money::parse_exact(raw)?,
            None => debit.checked_add(credit)?,
        };
        lines.push(CreateDraftLineInput {
            account_code: line.account_code,
            currency_code: line.currency_code.unwrap_or_else(|| "VND".to_owned()),
            orig_amount,
            fx_rate,
            debit,
            credit,
            dim_dept: line.dim_dept,
            dim_project: line.dim_project,
            branch_id: line.branch_id,
        });
    }

    let out = state.gl.create_draft(
        actor,
        CreateDraftInput {
            voucher_type: req.voucher_type,
            posting_date: req.posting_date,
            description: req.description,
            intercompany: req.intercompany,
            lines,
        },
    )?;

    Ok((StatusCode::CREATED, Json(out.into())))
}

/// `POST /api/v1/companies/{id}/vouchers/{vid}/post`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC/SoD, period-lock, or storage failures.
pub async fn post_voucher(
    State(state): State<GlState>,
    GlSession(session): GlSession,
    Path((company_id, voucher_id)): Path<(CompanyId, VoucherId)>,
) -> Result<Json<VoucherResponse>, ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let out = state
        .gl
        .post_voucher(actor, PostVoucherInput { voucher_id })?;
    Ok(Json(out.into()))
}

/// `POST /api/v1/companies/{id}/vouchers/{vid}/void`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC/SoD, period-lock, or storage failures.
pub async fn void_voucher(
    State(state): State<GlState>,
    GlSession(session): GlSession,
    Path((company_id, voucher_id)): Path<(CompanyId, VoucherId)>,
    Json(req): Json<VoidVoucherRequest>,
) -> Result<Json<VoucherResponse>, ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let out = state.gl.void_voucher(
        actor,
        VoidVoucherInput {
            voucher_id,
            reason: req.reason,
        },
    )?;
    Ok(Json(out.into()))
}

/// `POST /api/v1/companies/{id}/periods/{y}/{m}/close`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC, validation, or storage failures.
pub async fn close_period(
    State(state): State<GlState>,
    GlSession(session): GlSession,
    Path((company_id, year, month)): Path<(CompanyId, i32, u8)>,
) -> Result<Json<PeriodResponse>, ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let out = state
        .gl
        .close_period(actor, ClosePeriodInput { year, month })?;
    Ok(Json(out.into()))
}

/// `POST /api/v1/companies/{id}/periods/{y}/{m}/reopen`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, RBAC, validation, or storage failures.
pub async fn reopen_period(
    State(state): State<GlState>,
    GlSession(session): GlSession,
    Path((company_id, year, month)): Path<(CompanyId, i32, u8)>,
    Json(req): Json<ReopenPeriodRequest>,
) -> Result<Json<PeriodResponse>, ApiError> {
    let actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let out = state.gl.reopen_period(
        actor,
        ReopenPeriodInput {
            year,
            month,
            reason: req.reason,
        },
    )?;
    Ok(Json(out.into()))
}

/// Query parameters for `GET /api/v1/companies/{id}/trial-balance`.
#[derive(Debug, Deserialize)]
pub struct TrialBalanceQuery {
    /// Accounting period year.
    pub year: i32,
    /// Accounting period month (`1..=12`).
    pub month: u8,
}

/// JSON DTO for a single trial balance row.
#[derive(Debug, Serialize)]
pub struct TrialBalanceRowDto {
    /// Account code.
    pub account_code: String,
    /// Total debit turnover.
    pub debit_total: Money,
    /// Total credit turnover.
    pub credit_total: Money,
}

/// `GET /api/v1/companies/{id}/trial-balance?year=YYYY&month=M`
///
/// # Errors
///
/// Returns [`ApiError`] on authentication, company membership, or storage failures.
pub async fn get_trial_balance(
    State(state): State<GlState>,
    GlSession(session): GlSession,
    Path(company_id): Path<CompanyId>,
    Query(query): Query<TrialBalanceQuery>,
) -> Result<Json<Vec<TrialBalanceRowDto>>, ApiError> {
    let _actor = resolve_company_actor(state.auth.as_ref(), &session, company_id)?;
    let backend = state
        .trial_balance
        .as_ref()
        .ok_or_else(ApiError::internal)?;
    let rows = backend.trial_balance(company_id, query.year, query.month)?;
    Ok(Json(
        rows.into_iter()
            .map(|r| TrialBalanceRowDto {
                account_code: r.account_code,
                debit_total: r.debit_total,
                credit_total: r.credit_total,
            })
            .collect(),
    ))
}
