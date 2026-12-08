//! Cash & Bank (`CASH`) application module, use-cases, and service facade (`SPEC-CASH-001`).

pub mod bank;
pub mod dto;
pub mod ports;
pub mod vouchers;

use std::sync::Arc;

use domain::cash::CashVoucherLines;
use domain::gl::period::AccountingPeriod;
use domain::{AccountingError, BankAccountId, CashVoucherId, CompanyId};

use crate::error::AppError;
use crate::gl::dto::ActorContext;
use crate::gl::ports::{CompanyGlConfig, StoredVoucherLine};
use crate::ports::Clock;

pub use bank::{create_bank_account, get_cash_balance, import_bank_statements, list_bank_accounts};
pub use dto::{
    BankAccountOutput, BankStatementImportOutput, BankStatementLineInput, BankStatementLineOutput,
    BankStatementLineStatus, CashBalanceOutput, CashVoucherOutput, CreateBankAccountInput,
    CreateCashDraftInput, ImportBankStatementsInput, PostCashVoucherInput, VoidCashVoucherInput,
};
pub use ports::{
    CashTx, CashUnitOfWork, StoredBankAccount, StoredBankStatementLine, StoredCashVoucher,
};
pub use vouchers::{create_cash_draft, post_cash_voucher, void_cash_voucher};

/// Object-safe Cash & Bank use-case facade for interface adapters (`crates/api`).
pub trait CashUseCases: Send + Sync {
    /// Registers a new company bank account (`112*`).
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC, validation, domain, conflict, or storage failures.
    fn create_bank_account(
        &self,
        actor: ActorContext,
        input: CreateBankAccountInput,
    ) -> Result<BankAccountOutput, AppError>;

    /// Lists all bank accounts belonging to `actor.company_id`.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC, not-found, domain, or storage failures.
    fn list_bank_accounts(&self, actor: ActorContext) -> Result<Vec<BankAccountOutput>, AppError>;

    /// Creates an unposted `DRAFT` cash or bank voucher (`PT`, `PC`, `BC`, `BN`).
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC, validation, conflict, domain, or storage failures.
    fn create_cash_draft(
        &self,
        actor: ActorContext,
        input: CreateCashDraftInput,
    ) -> Result<CashVoucherOutput, AppError>;

    /// Posts a `DRAFT` cash or bank voucher after enforcing SoD, period lock,
    /// `BR-CASH-001` balance checks, and `BR-CASH-002` compliance.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC/SoD, period-lock, negative-cash, conflict, validation, or storage failures.
    fn post_cash_voucher(
        &self,
        actor: ActorContext,
        input: PostCashVoucherInput,
    ) -> Result<CashVoucherOutput, AppError>;

    /// Non-destructively voids a `POSTED` cash or bank voucher (blocked if matched to a statement).
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC/SoD, period-lock, conflict, validation, or storage failures.
    fn void_cash_voucher(
        &self,
        actor: ActorContext,
        input: VoidCashVoucherInput,
    ) -> Result<CashVoucherOutput, AppError>;

    /// Imports bank statement lines and executes deterministic 1-to-1 auto-matching (`BR-CASH-003`).
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC, validation, not-found, domain, or storage failures.
    fn import_bank_statements(
        &self,
        actor: ActorContext,
        input: ImportBankStatementsInput,
    ) -> Result<BankStatementImportOutput, AppError>;

    /// Computes the net posted GL balance (`Σ(debit) - Σ(credit)`) for a cash or bank account.
    ///
    /// # Errors
    ///
    /// Propagates [`AppError`] on RBAC, validation, not-found, or storage failures.
    fn get_cash_balance(
        &self,
        actor: ActorContext,
        account_code: &str,
    ) -> Result<CashBalanceOutput, AppError>;
}

/// Concrete [`CashUseCases`] service backed by a [`CashUnitOfWork`] and server [`Clock`].
pub struct CashService<U: CashUnitOfWork> {
    uow: U,
    clock: Arc<dyn Clock>,
}

impl<U: CashUnitOfWork> CashService<U> {
    /// Constructs a new [`CashService`] from a unit-of-work and server clock.
    #[must_use]
    pub fn new(uow: U, clock: Arc<dyn Clock>) -> Self {
        Self { uow, clock }
    }
}

impl<U: CashUnitOfWork> CashUseCases for CashService<U> {
    fn create_bank_account(
        &self,
        actor: ActorContext,
        input: CreateBankAccountInput,
    ) -> Result<BankAccountOutput, AppError> {
        bank::create_bank_account(&self.uow, &self.clock, actor, input)
    }

    fn list_bank_accounts(&self, actor: ActorContext) -> Result<Vec<BankAccountOutput>, AppError> {
        bank::list_bank_accounts(&self.uow, actor)
    }

    fn create_cash_draft(
        &self,
        actor: ActorContext,
        input: CreateCashDraftInput,
    ) -> Result<CashVoucherOutput, AppError> {
        vouchers::create_cash_draft(&self.uow, &self.clock, actor, input)
    }

    fn post_cash_voucher(
        &self,
        actor: ActorContext,
        input: PostCashVoucherInput,
    ) -> Result<CashVoucherOutput, AppError> {
        vouchers::post_cash_voucher(&self.uow, &self.clock, actor, input)
    }

    fn void_cash_voucher(
        &self,
        actor: ActorContext,
        input: VoidCashVoucherInput,
    ) -> Result<CashVoucherOutput, AppError> {
        vouchers::void_cash_voucher(&self.uow, &self.clock, actor, input)
    }

    fn import_bank_statements(
        &self,
        actor: ActorContext,
        input: ImportBankStatementsInput,
    ) -> Result<BankStatementImportOutput, AppError> {
        bank::import_bank_statements(&self.uow, &self.clock, actor, input)
    }

    fn get_cash_balance(
        &self,
        actor: ActorContext,
        account_code: &str,
    ) -> Result<CashBalanceOutput, AppError> {
        bank::get_cash_balance(&self.uow, actor, account_code)
    }
}

pub(super) fn load_verified_company(
    tx: &dyn CashTx,
    company_id: CompanyId,
) -> Result<CompanyGlConfig, AppError> {
    let company = tx
        .get_company_config(company_id)?
        .ok_or_else(|| AppError::NotFound(format!("company {company_id}")))?;
    if company.company_id != company_id {
        return Err(AppError::Domain(AccountingError::TenantMismatch));
    }
    if company.functional_currency != "VND" {
        return Err(AppError::Validation(format!(
            "unsupported functional_currency '{}'; only VND is supported",
            company.functional_currency
        )));
    }
    Ok(company)
}

pub(super) fn load_verified_bank_account(
    tx: &dyn CashTx,
    company_id: CompanyId,
    bank_account_id: BankAccountId,
) -> Result<StoredBankAccount, AppError> {
    let bank = tx
        .get_bank_account(company_id, bank_account_id)?
        .ok_or_else(|| AppError::NotFound(format!("bank_account {bank_account_id}")))?;
    if bank.company_id != company_id {
        return Err(AppError::Domain(AccountingError::TenantMismatch));
    }
    Ok(bank)
}

pub(super) fn verify_account_exists(
    tx: &dyn CashTx,
    company_id: CompanyId,
    account_code: &str,
) -> Result<(), AppError> {
    if !tx.account_exists(company_id, account_code)? {
        return Err(AppError::Validation(format!(
            "account_code '{account_code}' does not exist in chart of accounts"
        )));
    }
    Ok(())
}

pub(super) fn ensure_period_open(
    tx: &dyn CashTx,
    company_id: CompanyId,
    year: i32,
    month: u8,
) -> Result<(), AppError> {
    let stored_period = tx.get_period(company_id, year, month)?;
    let period = match stored_period {
        Some(sp) => {
            if sp.company_id != company_id {
                return Err(AppError::Domain(AccountingError::TenantMismatch));
            }
            sp.period
        }
        None => AccountingPeriod::open(year, month)?,
    };
    period.ensure_open()?;
    Ok(())
}

pub(super) fn normalize_optional_str(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub(super) fn load_verified_cash_voucher(
    tx: &dyn CashTx,
    company_id: CompanyId,
    cash_voucher_id: CashVoucherId,
) -> Result<StoredCashVoucher, AppError> {
    let voucher = tx
        .get_cash_voucher(company_id, cash_voucher_id)?
        .ok_or_else(|| AppError::NotFound(format!("cash_voucher {cash_voucher_id}")))?;
    if voucher.company_id != company_id {
        return Err(AppError::Domain(AccountingError::TenantMismatch));
    }
    Ok(voucher)
}

pub(super) fn validate_bank_for_voucher(
    bank: &StoredBankAccount,
    lines: &CashVoucherLines,
) -> Result<(), AppError> {
    if !bank.is_active {
        return Err(AppError::Conflict("bank account is inactive".to_owned()));
    }
    if bank.currency_code != lines.currency_code {
        return Err(AppError::Validation(format!(
            "voucher currency '{}' does not match bank account currency '{}'",
            lines.currency_code, bank.currency_code
        )));
    }
    if bank.gl_account_code != lines.cash_account_code {
        return Err(AppError::Validation(format!(
            "cash_account_code '{}' does not match bank account gl_account_code '{}'",
            lines.cash_account_code, bank.gl_account_code
        )));
    }
    if bank.overdraft_limit.is_negative() {
        return Err(AppError::Domain(AccountingError::NegativeAmount));
    }
    Ok(())
}

pub(super) fn build_gl_lines(lines: &CashVoucherLines) -> Result<Vec<StoredVoucherLine>, AppError> {
    let [first, second] = lines.to_gl_lines()?;
    let to_stored = |line_no, l: domain::gl::VoucherLine| StoredVoucherLine {
        line_no,
        account_code: l.account_code,
        currency_code: lines.currency_code.clone(),
        orig_amount: lines.orig_amount,
        fx_rate: lines.fx_rate,
        debit: l.debit,
        credit: l.credit,
        dim_dept: None,
        dim_project: None,
        branch_id: None,
    };
    Ok(vec![to_stored(1, first), to_stored(2, second)])
}
