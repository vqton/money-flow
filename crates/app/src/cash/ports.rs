//! Cash & Bank (`CASH`) persistence, sequencing, and audit ports (`SPEC-CASH-001`).

use domain::cash::{CashVoucherKind, PaymentMethod};
use domain::gl::VoucherStatus;
use domain::{
    BankAccountId, BankStatementLineId, CashVoucherId, CompanyId, Money, UserId, VoucherId,
};

use crate::cash::dto::{BankStatementLineStatus, CashVoucherOutput};
use crate::error::AppError;
use crate::gl::ports::{CompanyGlConfig, StoredPeriod, StoredVoucher};

/// Persisted company bank account record used by [`CashTx`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredBankAccount {
    /// Server-assigned bank account UUID.
    pub id: BankAccountId,
    /// Tenant company UUID (defense-in-depth).
    pub company_id: CompanyId,
    /// Bank account number (unique per company).
    pub bank_acc_no: String,
    /// Bank institution name.
    pub bank_name: String,
    /// Normalized 3-letter uppercase ISO 4217 currency code.
    pub currency_code: String,
    /// Linked GL Chart of Accounts code (e.g., `"1121"`, `"1122"`).
    pub gl_account_code: String,
    /// Non-negative overdraft limit in functional `VND`.
    pub overdraft_limit: Money,
    /// Whether the bank account is active.
    pub is_active: bool,
    /// Server UTC RFC-3339 creation timestamp.
    pub created_at: String,
}

/// Persisted cash/bank subledger voucher record used by [`CashTx`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredCashVoucher {
    /// Server-assigned cash voucher UUID.
    pub id: CashVoucherId,
    /// Tenant company UUID (defense-in-depth).
    pub company_id: CompanyId,
    /// Statutory voucher kind (`PT`, `PC`, `BC`, `BN`).
    pub kind: CashVoucherKind,
    /// Derived payment method (`Cash` or `Bank`).
    pub payment_method: PaymentMethod,
    /// Linked company bank account UUID (for `BC`/`BN`).
    pub bank_account_id: Option<BankAccountId>,
    /// Cash or bank GL account code.
    pub cash_account_code: String,
    /// Counterpart GL account code.
    pub counterpart_account_code: String,
    /// Normalized 3-letter uppercase ISO 4217 currency code.
    pub currency_code: String,
    /// Original transaction-currency amount.
    pub orig_amount: Money,
    /// Translation FX rate to `VND`.
    pub fx_rate: Money,
    /// Functional `VND` amount.
    pub amount_vnd: Money,
    /// Posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Period calendar year derived from `posting_date`.
    pub period_year: i32,
    /// Period calendar month (`1..=12`) derived from `posting_date`.
    pub period_month: u8,
    /// Voucher description.
    pub description: String,
    /// Optional trimmed supplier tax code (`MST`).
    pub supplier_tax_code: Option<String>,
    /// Optional trimmed invoice or bank reference.
    pub invoice_ref: Option<String>,
    /// Whether input VAT is deductible under `BR-CASH-002`.
    pub vat_deductible: bool,
    /// Whether the expense is deductible for CIT under `BR-CASH-002`.
    pub cit_deductible: bool,
    /// Machine-readable compliance reason code when flagged (`None` when compliant).
    pub compliance_reason: Option<String>,
    /// Lifecycle status (`Draft`, `Posted`, `Voided`).
    pub status: VoucherStatus,
    /// Linked GL voucher UUID once posted.
    pub gl_voucher_id: Option<VoucherId>,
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
}

impl From<StoredCashVoucher> for CashVoucherOutput {
    fn from(v: StoredCashVoucher) -> Self {
        Self {
            id: v.id,
            company_id: v.company_id,
            kind: v.kind,
            payment_method: v.payment_method,
            bank_account_id: v.bank_account_id,
            cash_account_code: v.cash_account_code,
            counterpart_account_code: v.counterpart_account_code,
            currency_code: v.currency_code,
            orig_amount: v.orig_amount,
            fx_rate: v.fx_rate,
            amount_vnd: v.amount_vnd,
            posting_date: v.posting_date,
            period_year: v.period_year,
            period_month: v.period_month,
            description: v.description,
            supplier_tax_code: v.supplier_tax_code,
            invoice_ref: v.invoice_ref,
            vat_deductible: v.vat_deductible,
            cit_deductible: v.cit_deductible,
            compliance_reason: v.compliance_reason,
            status: v.status,
            gl_voucher_id: v.gl_voucher_id,
            maker_id: v.maker_id,
            checker_id: v.checker_id,
            voided_by: v.voided_by,
            created_at: v.created_at,
            posted_at: v.posted_at,
            voided_at: v.voided_at,
        }
    }
}

/// Persisted imported bank statement line record used by [`CashTx`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredBankStatementLine {
    /// Server-assigned bank statement line UUID.
    pub id: BankStatementLineId,
    /// Tenant company UUID (defense-in-depth).
    pub company_id: CompanyId,
    /// Target bank account UUID.
    pub bank_account_id: BankAccountId,
    /// Bank transaction date (`YYYY-MM-DD`).
    pub tx_date: String,
    /// `true` for bank credit/inflow, `false` for bank debit/outflow.
    pub is_credit: bool,
    /// Transaction amount.
    pub amount: Money,
    /// Statement line description.
    pub description: String,
    /// Optional trimmed bank reference.
    pub reference: Option<String>,
    /// Reconciliation status (`Unmatched` or `Matched`).
    pub status: BankStatementLineStatus,
    /// Matched posted bank voucher UUID, if reconciled.
    pub matched_cash_voucher_id: Option<CashVoucherId>,
    /// Server UTC RFC-3339 import timestamp.
    pub imported_at: String,
}

/// Transaction-scoped Cash & Bank persistence, ID generation, sequencing, and audit port.
///
/// All methods execute within a single atomic write transaction (`BEGIN IMMEDIATE` in SQLite).
/// Intentionally does not require `Send` or `Sync` so `rusqlite::Transaction` wrappers can implement it.
pub trait CashTx {
    /// Allocates a new server-assigned [`BankAccountId`] inside the transaction.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] if ID allocation fails.
    fn next_bank_account_id(&mut self) -> Result<BankAccountId, AppError>;

    /// Allocates a new server-assigned [`CashVoucherId`] inside the transaction.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] if ID allocation fails.
    fn next_cash_voucher_id(&mut self) -> Result<CashVoucherId, AppError>;

    /// Allocates a new server-assigned [`VoucherId`] for the linked GL voucher inside the transaction.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] if ID allocation fails.
    fn next_gl_voucher_id(&mut self) -> Result<VoucherId, AppError>;

    /// Allocates a new server-assigned [`BankStatementLineId`] inside the transaction.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] if ID allocation fails.
    fn next_statement_line_id(&mut self) -> Result<BankStatementLineId, AppError>;

    /// Allocates the next gap-free official voucher number (`{TYPE}-{YYYYMM}-{NNNN}`)
    /// inside the posting transaction.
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

    /// Appends an immutable `audit_logs` record inside the same atomic transaction (`AGENTS.md` §4.4).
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

    /// Inserts a newly created company bank account.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Conflict`] on duplicate `(company_id, bank_acc_no)` or
    /// [`AppError::Storage`] on persistence failure.
    fn insert_bank_account(&mut self, account: &StoredBankAccount) -> Result<(), AppError>;

    /// Loads a bank account by `(company_id, bank_account_id)`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn get_bank_account(
        &self,
        company_id: CompanyId,
        bank_account_id: BankAccountId,
    ) -> Result<Option<StoredBankAccount>, AppError>;

    /// Lists all bank accounts belonging to `company_id`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn list_bank_accounts(&self, company_id: CompanyId)
    -> Result<Vec<StoredBankAccount>, AppError>;

    /// Computes net posted GL balance (`Σ(debit) - Σ(credit)`) for `account_code` across `POSTED` `voucher_lines`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn get_gl_account_balance(
        &self,
        company_id: CompanyId,
        account_code: &str,
    ) -> Result<Money, AppError>;

    /// Sums `amount_vnd` of `POSTED` cash payment (`kind = 'PC' AND payment_method = 'CASH' AND status = 'POSTED'`)
    /// vouchers to `supplier_tax_code` on `posting_date` for `BR-CASH-002` daily aggregation.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn sum_posted_cash_to_supplier_on_date(
        &self,
        company_id: CompanyId,
        supplier_tax_code: &str,
        posting_date: &str,
    ) -> Result<Money, AppError>;

    /// Returns `true` if `cash_voucher_id` is currently reconciled (`MATCHED`) to any bank statement line.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn is_voucher_matched(
        &self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
    ) -> Result<bool, AppError>;

    /// Inserts a newly created `DRAFT` cash/bank voucher.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Conflict`] or [`AppError::Storage`] if insertion fails.
    fn insert_cash_voucher(&mut self, voucher: &StoredCashVoucher) -> Result<(), AppError>;

    /// Loads a cash/bank voucher by `(company_id, cash_voucher_id)`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn get_cash_voucher(
        &self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
    ) -> Result<Option<StoredCashVoucher>, AppError>;

    /// Updates a `DRAFT` cash/bank voucher to `POSTED` with linked GL voucher, number, checker,
    /// server timestamp, and authoritative `BR-CASH-002` compliance flags.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Conflict`], [`AppError::NotFound`], or [`AppError::Storage`] on failure.
    #[allow(clippy::too_many_arguments)]
    fn update_cash_voucher_posted(
        &mut self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
        gl_voucher_id: VoucherId,
        voucher_number: &str,
        checker_id: UserId,
        posted_at: &str,
        vat_deductible: bool,
        cit_deductible: bool,
        compliance_reason: Option<&str>,
    ) -> Result<(), AppError>;

    /// Updates a `POSTED` cash/bank voucher to `VOIDED` non-destructively.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Conflict`], [`AppError::NotFound`], or [`AppError::Storage`] on failure.
    fn update_cash_voucher_voided(
        &mut self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
        voided_by: UserId,
        reason: &str,
        voided_at: &str,
    ) -> Result<(), AppError>;

    /// Directly inserts a balanced `POSTED` GL voucher and its 2 lines into `vouchers` + `voucher_lines`
    /// inside the same transaction so `GL` remains a pure sink without calling `Cash`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Conflict`] or [`AppError::Storage`] if insertion fails.
    fn insert_posted_gl_voucher(&mut self, voucher: &StoredVoucher) -> Result<(), AppError>;

    /// Marks the linked `POSTED` GL voucher as `VOIDED` inside the same transaction.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Conflict`], [`AppError::NotFound`], or [`AppError::Storage`] on failure.
    fn mark_gl_voucher_voided(
        &mut self,
        company_id: CompanyId,
        voucher_id: VoucherId,
        voided_by: UserId,
        reason: &str,
        voided_at: &str,
    ) -> Result<(), AppError>;

    /// Inserts newly imported bank statement lines (`UNMATCHED`).
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] or [`AppError::Conflict`] if insertion fails.
    fn insert_statement_lines(&mut self, lines: &[StoredBankStatementLine])
    -> Result<(), AppError>;

    /// Lists all `UNMATCHED` statement lines for `(company_id, bank_account_id)`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn list_unmatched_statement_lines(
        &self,
        company_id: CompanyId,
        bank_account_id: BankAccountId,
    ) -> Result<Vec<StoredBankStatementLine>, AppError>;

    /// Lists all `POSTED` bank vouchers (`BC`/`BN`) for `(company_id, bank_account_id)` that are not
    /// yet matched by any `MATCHED` bank statement line.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Storage`] on persistence failure.
    fn list_unmatched_posted_bank_vouchers(
        &self,
        company_id: CompanyId,
        bank_account_id: BankAccountId,
    ) -> Result<Vec<StoredCashVoucher>, AppError>;

    /// Marks an `UNMATCHED` bank statement line as `MATCHED` to `cash_voucher_id`.
    ///
    /// # Errors
    ///
    /// Returns [`AppError::Conflict`], [`AppError::NotFound`], or [`AppError::Storage`] on failure.
    fn mark_statement_matched(
        &mut self,
        company_id: CompanyId,
        statement_line_id: BankStatementLineId,
        cash_voucher_id: CashVoucherId,
    ) -> Result<(), AppError>;
}

/// Unit-of-Work port executing Cash & Bank mutations inside an isolated, atomic per-tenant write transaction.
///
/// Contract: if `f` returns `Err(e)`, the adapter MUST roll back all state changes and return `Err(e)`.
pub trait CashUnitOfWork: Send + Sync {
    /// Executes `f` atomically inside a write transaction for `company_id`.
    ///
    /// # Errors
    ///
    /// Propagates any [`AppError`] returned by the transaction manager or by `f`.
    fn execute<T, F>(&self, company_id: CompanyId, f: F) -> Result<T, AppError>
    where
        F: FnOnce(&mut dyn CashTx) -> Result<T, AppError> + Send + 'static,
        T: Send + 'static;
}
