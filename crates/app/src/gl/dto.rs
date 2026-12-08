//! Data Transfer Objects and caller context for General Ledger (`GL`) use-cases.

use domain::auth::Role;
use domain::gl::VoucherStatus;
use domain::{CompanyId, Money, UserId, VoucherId};

use crate::error::AppError;
use crate::gl::ports::StoredVoucherLine;

/// Verified server-derived caller context (`ADR-0003`, `SPEC-FND-002`).
///
/// Never constructed from unverified client JSON `actor`/`created_by` fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorContext {
    /// Authenticated tenant company identifier.
    pub company_id: CompanyId,
    /// Authenticated user identifier.
    pub user_id: UserId,
    /// Authenticated role for RBAC and SoD checks.
    pub role: Role,
}

/// Single line input for `create_draft`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateDraftLineInput {
    /// Chart of Accounts code (e.g., `"1111"`, `"5111"`).
    pub account_code: String,
    /// ISO 4217 transaction currency code (e.g., `"VND"`, `"USD"`).
    pub currency_code: String,
    /// Original transaction-currency amount (`>= 0`).
    pub orig_amount: Money,
    /// Translation FX rate (`> 0`; must equal `1` when `currency_code == "VND"`).
    pub fx_rate: Money,
    /// Translated debit amount in functional currency (`VND`).
    pub debit: Money,
    /// Translated credit amount in functional currency (`VND`).
    pub credit: Money,
    /// Optional department analytic dimension.
    pub dim_dept: Option<String>,
    /// Optional project analytic dimension.
    pub dim_project: Option<String>,
    /// Optional intra-company branch identifier.
    pub branch_id: Option<String>,
}

impl CreateDraftLineInput {
    /// Constructs a `VND` debit line with `fx_rate = 1` and `orig_amount = amount`.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] if parsing the canonical `1` FX rate fails.
    pub fn vnd_debit(account_code: impl Into<String>, amount: Money) -> Result<Self, AppError> {
        let one = Money::parse_exact("1")?;
        Ok(Self {
            account_code: account_code.into(),
            currency_code: "VND".to_owned(),
            orig_amount: amount,
            fx_rate: one,
            debit: amount,
            credit: Money::ZERO,
            dim_dept: None,
            dim_project: None,
            branch_id: None,
        })
    }

    /// Constructs a `VND` credit line with `fx_rate = 1` and `orig_amount = amount`.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] if parsing the canonical `1` FX rate fails.
    pub fn vnd_credit(account_code: impl Into<String>, amount: Money) -> Result<Self, AppError> {
        let one = Money::parse_exact("1")?;
        Ok(Self {
            account_code: account_code.into(),
            currency_code: "VND".to_owned(),
            orig_amount: amount,
            fx_rate: one,
            debit: Money::ZERO,
            credit: amount,
            dim_dept: None,
            dim_project: None,
            branch_id: None,
        })
    }

    /// Constructs a foreign-currency debit line with explicit `fx_rate` and translated `amount_vnd`.
    #[must_use]
    pub fn fx_debit(
        account_code: impl Into<String>,
        currency_code: impl Into<String>,
        orig_amount: Money,
        fx_rate: Money,
        amount_vnd: Money,
    ) -> Self {
        Self {
            account_code: account_code.into(),
            currency_code: currency_code.into(),
            orig_amount,
            fx_rate,
            debit: amount_vnd,
            credit: Money::ZERO,
            dim_dept: None,
            dim_project: None,
            branch_id: None,
        }
    }

    /// Constructs a foreign-currency credit line with explicit `fx_rate` and translated `amount_vnd`.
    #[must_use]
    pub fn fx_credit(
        account_code: impl Into<String>,
        currency_code: impl Into<String>,
        orig_amount: Money,
        fx_rate: Money,
        amount_vnd: Money,
    ) -> Self {
        Self {
            account_code: account_code.into(),
            currency_code: currency_code.into(),
            orig_amount,
            fx_rate,
            debit: Money::ZERO,
            credit: amount_vnd,
            dim_dept: None,
            dim_project: None,
            branch_id: None,
        }
    }
}

/// Input DTO for `create_draft`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateDraftInput {
    /// Voucher type code (normalized to uppercase 1..=16 ASCII alphanumeric, e.g., `"PKT"`).
    pub voucher_type: String,
    /// Posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Human-readable voucher description.
    pub description: String,
    /// Intra-company elimination flag (`INV-09`).
    pub intercompany: bool,
    /// Debit and credit voucher lines.
    pub lines: Vec<CreateDraftLineInput>,
}

/// Input DTO for `post_voucher`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostVoucherInput {
    /// Target draft voucher identifier.
    pub voucher_id: VoucherId,
}

/// Input DTO for `void_voucher`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoidVoucherInput {
    /// Target posted voucher identifier.
    pub voucher_id: VoucherId,
    /// Mandatory non-empty void reason.
    pub reason: String,
}

/// Input DTO for `close_period`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClosePeriodInput {
    /// Calendar year (`1900..=9999`).
    pub year: i32,
    /// Calendar month (`1..=12`).
    pub month: u8,
}

/// Input DTO for `reopen_period`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReopenPeriodInput {
    /// Calendar year (`1900..=9999`).
    pub year: i32,
    /// Calendar month (`1..=12`).
    pub month: u8,
    /// Mandatory non-empty reason for reopening a closed period.
    pub reason: String,
}

/// Output DTO returned by voucher lifecycle use-cases (`create_draft`, `post_voucher`, `void_voucher`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoucherOutput {
    /// Server-assigned voucher UUID.
    pub id: VoucherId,
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Normalized uppercase voucher type code.
    pub voucher_type: String,
    /// Period calendar year derived from `posting_date`.
    pub period_year: i32,
    /// Period calendar month (`1..=12`) derived from `posting_date`.
    pub period_month: u8,
    /// Posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Voucher description.
    pub description: String,
    /// Current lifecycle status (`Draft`, `Posted`, `Voided`).
    pub status: VoucherStatus,
    /// Balanced functional total amount (`VND`).
    pub total_amount: Money,
    /// Intra-company elimination flag (`INV-09`).
    pub intercompany: bool,
    /// Server-derived creator (`UserId`).
    pub maker_id: UserId,
    /// Server-derived poster/approver (`UserId`), set on `POST`.
    pub checker_id: Option<UserId>,
    /// Server-derived voider (`UserId`), set on `VOID`.
    pub voided_by: Option<UserId>,
    /// Server UTC RFC-3339 creation timestamp.
    pub created_at: String,
    /// Server UTC RFC-3339 posting timestamp.
    pub posted_at: Option<String>,
    /// Server UTC RFC-3339 voiding timestamp.
    pub voided_at: Option<String>,
    /// Persisted voucher lines ordered by `line_no`.
    pub lines: Vec<StoredVoucherLine>,
}

/// Output DTO returned by period lifecycle use-cases (`close_period`, `reopen_period`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodOutput {
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Period calendar year.
    pub year: i32,
    /// Period calendar month (`1..=12`).
    pub month: u8,
    /// Whether the period is locked against posting/voiding.
    pub is_closed: bool,
    /// Server-derived user who closed the period (when closed).
    pub closed_by: Option<UserId>,
    /// Server UTC RFC-3339 timestamp when closed.
    pub closed_at: Option<String>,
}
