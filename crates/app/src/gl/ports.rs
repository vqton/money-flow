//! General Ledger (`GL`) persistence, sequencing, and audit ports.

use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::gl::period::AccountingPeriod;
use domain::{CompanyId, Money, UserId, VoucherId};

use crate::error::AppError;

/// Company-level GL configuration loaded inside a write transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanyGlConfig {
    /// Tenant company identifier.
    pub company_id: CompanyId,
    /// Statutory accounting regime (`Tt99_2025` or `Tt133_2016`).
    pub regime: AccountingRegime,
    /// Functional currency ISO 4217 code (must be `"VND"` in Phase 1 per `ADR-0007`).
    pub functional_currency: String,
    /// Optional VND materiality threshold (`None` = all `POST` require `ChiefAccountant` per `ADR-0006`).
    pub approval_threshold: Option<Money>,
}

/// Persisted voucher line record used by [`GlTx`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredVoucherLine {
    /// 1-based line sequence number within the voucher.
    pub line_no: u32,
    /// Chart of Accounts code (trimmed).
    pub account_code: String,
    /// ISO 4217 transaction currency code (3 uppercase ASCII letters).
    pub currency_code: String,
    /// Original transaction-currency amount (`>= 0`).
    pub orig_amount: Money,
    /// Translation FX rate (`> 0`; `1` for `VND`), represented via [`Money`].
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

/// Persisted voucher aggregate record used by [`GlTx`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredVoucher {
    /// Server-assigned voucher UUID.
    pub id: VoucherId,
    /// Tenant company UUID (defense-in-depth).
    pub company_id: CompanyId,
    /// Normalized uppercase voucher type code (e.g., `"PKT"`).
    pub voucher_type: String,
    /// Period calendar year derived from `posting_date`.
    pub period_year: i32,
    /// Period calendar month (`1..=12`) derived from `posting_date`.
    pub period_month: u8,
    /// Posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Voucher description.
    pub description: String,
    /// Lifecycle status (`Draft`, `Posted`, `Voided`).
    pub status: VoucherStatus,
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
    /// Voucher lines ordered by `line_no`.
    pub lines: Vec<StoredVoucherLine>,
}

/// Persisted accounting period record used by [`GlTx`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredPeriod {
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Domain period state (`year`, `month`, `is_closed`).
    pub period: AccountingPeriod,
    /// Server-derived user who closed the period (when closed).
    pub closed_by: Option<UserId>,
    /// Server UTC RFC-3339 timestamp when closed.
    pub closed_at: Option<String>,
}

/// Transaction-scoped GL persistence, ID generation, sequencing, and audit port.
///
/// All methods execute within a single atomic write transaction (`BEGIN IMMEDIATE` in SQLite).
/// Intentionally does not require `Send` or `Sync` so `rusqlite::Transaction` wrappers can implement it.
pub trait GlTx {
    /// Allocates a new server-assigned [`VoucherId`] inside the transaction.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] if ID allocation fails.
    fn next_voucher_id(&mut self) -> Result<VoucherId, AppError>;

    /// Allocates the next gap-free official voucher number (`{TYPE}-{YYYYMM}-{NNNN}`)
    /// inside the posting transaction (`INV-08`).
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] if sequencing fails.
    fn next_voucher_number(
        &mut self,
        company_id: CompanyId,
        voucher_type: &str,
        year: i32,
        month: u8,
    ) -> Result<String, AppError>;

    /// Appends an immutable `audit_logs` record inside the same atomic transaction (`INV-FND-12`).
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] if audit insertion fails.
    fn record_audit(
        &mut self,
        company_id: Option<CompanyId>,
        actor: UserId,
        action: &str,
        entity_type: &str,
        entity_id: &str,
        details: &str,
    ) -> Result<(), AppError>;

    /// Loads company GL configuration for `company_id`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn get_company_config(
        &self,
        company_id: CompanyId,
    ) -> Result<Option<CompanyGlConfig>, AppError>;

    /// Returns `true` if `account_code` exists in `company_id`'s Chart of Accounts.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn account_exists(&self, company_id: CompanyId, account_code: &str) -> Result<bool, AppError>;

    /// Inserts a newly created `DRAFT` voucher and its lines.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] or [`AppError::Conflict`] if insertion fails.
    fn insert_voucher(&mut self, voucher: &StoredVoucher) -> Result<(), AppError>;

    /// Loads a voucher and its lines by `(company_id, voucher_id)`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn get_voucher(
        &self,
        company_id: CompanyId,
        voucher_id: VoucherId,
    ) -> Result<Option<StoredVoucher>, AppError>;

    /// Transitions a `DRAFT` voucher to `POSTED` with server-assigned number, checker, and timestamp.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] or [`AppError::Conflict`] if the update fails.
    fn mark_voucher_posted(
        &mut self,
        company_id: CompanyId,
        voucher_id: VoucherId,
        voucher_number: &str,
        checker_id: UserId,
        posted_at: &str,
    ) -> Result<(), AppError>;

    /// Transitions a `POSTED` voucher to `VOIDED` non-destructively with actor, reason, and timestamp.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] or [`AppError::Conflict`] if the update fails.
    fn mark_voucher_voided(
        &mut self,
        company_id: CompanyId,
        voucher_id: VoucherId,
        voided_by: UserId,
        reason: &str,
        voided_at: &str,
    ) -> Result<(), AppError>;

    /// Loads an accounting period record for `(company_id, year, month)`, if persisted.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn get_period(
        &self,
        company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<Option<StoredPeriod>, AppError>;

    /// Upserts an accounting period's lock state (`is_closed`, `closed_by`, `closed_at`).
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn save_period(&mut self, period: &StoredPeriod) -> Result<(), AppError>;
}

/// Unit-of-Work port executing GL mutations inside an isolated, atomic per-tenant write transaction.
///
/// Contract: if `f` returns `Err(e)`, the adapter MUST roll back all state changes (including
/// voucher rows, sequence increments, period locks, and `audit_logs` inserts) and return `Err(e)`.
pub trait GlUnitOfWork: Send + Sync {
    /// Executes `f` atomically inside a write transaction for `company_id`.
    ///
    /// # Errors
    ///
    /// Propagates any [`AppError`] returned by the transaction manager or by `f`.
    fn execute<T, F>(&self, company_id: CompanyId, f: F) -> Result<T, AppError>
    where
        F: FnOnce(&mut dyn GlTx) -> Result<T, AppError> + Send + 'static,
        T: Send + 'static;
}
