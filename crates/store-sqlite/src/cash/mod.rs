//! SQLite implementation of `app::cash::ports::{CashUnitOfWork, CashTx}` (`SPEC-CASH-001`).

mod bank;
mod vouchers;

use std::sync::{Arc, Mutex};

use app::cash::ports::{
    CashTx, CashUnitOfWork, StoredBankAccount, StoredBankStatementLine, StoredCashVoucher,
};
use app::error::AppError;
use app::gl::ports::{CompanyGlConfig, StoredPeriod, StoredVoucher};
use app::ports::Clock;
use domain::gl::account::AccountingRegime;
use domain::gl::period::AccountingPeriod;
use domain::{
    BankAccountId, BankStatementLineId, CashVoucherId, CompanyId, Money, UserId, VoucherId,
};
use rusqlite::{ErrorCode, OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::StoreError;
use crate::audit::append_audit_in_tx;
use crate::pool::ClientPool;

/// SQLite-backed [`CashUnitOfWork`] executing each Cash & Bank mutation inside `BEGIN IMMEDIATE`.
pub struct SqliteCashUnitOfWork {
    pool: Arc<ClientPool>,
    clock: Arc<dyn Clock>,
}

impl SqliteCashUnitOfWork {
    /// Creates a [`SqliteCashUnitOfWork`] backed by `pool` and server `clock`.
    #[must_use]
    pub fn new(pool: Arc<ClientPool>, clock: Arc<dyn Clock>) -> Self {
        Self { pool, clock }
    }
}

impl CashUnitOfWork for SqliteCashUnitOfWork {
    fn execute<T, F>(&self, company_id: CompanyId, f: F) -> Result<T, AppError>
    where
        F: FnOnce(&mut dyn CashTx) -> Result<T, AppError> + Send + 'static,
        T: Send + 'static,
    {
        let writer = self
            .pool
            .writer(&company_id.0.to_string())
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let clock = Arc::clone(&self.clock);
        let captured: Arc<Mutex<Option<AppError>>> = Arc::new(Mutex::new(None));
        let captured_tx = Arc::clone(&captured);

        let res = writer.write_immediate(move |tx| {
            let mut cash_tx = SqliteCashTx { tx, clock };
            match f(&mut cash_tx) {
                Ok(val) => Ok(val),
                Err(app_err) => {
                    if let Ok(mut guard) = captured_tx.lock() {
                        *guard = Some(app_err);
                    }
                    // Signal WriterActor to abort and drop the transaction without committing.
                    Err(StoreError::WriterClosed)
                }
            }
        });

        match res {
            Ok(val) => Ok(val),
            Err(store_err) => {
                if let Ok(mut guard) = captured.lock()
                    && let Some(app_err) = guard.take()
                {
                    return Err(app_err);
                }
                Err(AppError::Storage(store_err.to_string()))
            }
        }
    }
}

struct SqliteCashTx<'a> {
    tx: &'a Transaction<'a>,
    clock: Arc<dyn Clock>,
}

pub(super) fn storage_err(err: impl std::fmt::Display) -> AppError {
    AppError::Storage(err.to_string())
}

pub(super) fn constraint_or_storage_err(err: rusqlite::Error) -> AppError {
    if let rusqlite::Error::SqliteFailure(ref sqlite_err, _) = err
        && sqlite_err.code == ErrorCode::ConstraintViolation
    {
        return AppError::Conflict(err.to_string());
    }
    AppError::Storage(err.to_string())
}

pub(super) fn parse_money(raw: &str) -> Result<Money, AppError> {
    Money::parse_exact(raw).map_err(AppError::from)
}

pub(super) fn parse_uuid(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(storage_err)
}

impl CashTx for SqliteCashTx<'_> {
    fn next_bank_account_id(&mut self) -> Result<BankAccountId, AppError> {
        Ok(BankAccountId(Uuid::new_v4()))
    }

    fn next_cash_voucher_id(&mut self) -> Result<CashVoucherId, AppError> {
        Ok(CashVoucherId(Uuid::new_v4()))
    }

    fn next_gl_voucher_id(&mut self) -> Result<VoucherId, AppError> {
        Ok(VoucherId(Uuid::new_v4()))
    }

    fn next_statement_line_id(&mut self) -> Result<BankStatementLineId, AppError> {
        Ok(BankStatementLineId(Uuid::new_v4()))
    }

    fn next_voucher_number(
        &mut self,
        company_id: CompanyId,
        voucher_type: &str,
        year: i32,
        month: u8,
    ) -> Result<String, AppError> {
        let cid = company_id.0.to_string();
        self.tx
            .execute(
                "INSERT INTO voucher_sequences (company_id, voucher_type, period_year, period_month, last_seq)
                 VALUES (?1, ?2, ?3, ?4, 1)
                 ON CONFLICT(company_id, voucher_type, period_year, period_month)
                 DO UPDATE SET last_seq = last_seq + 1",
                params![cid, voucher_type, year, i64::from(month)],
            )
            .map_err(storage_err)?;

        let seq: i64 = self
            .tx
            .query_row(
                "SELECT last_seq FROM voucher_sequences
                 WHERE company_id = ?1 AND voucher_type = ?2 AND period_year = ?3 AND period_month = ?4",
                params![cid, voucher_type, year, i64::from(month)],
                |r| r.get(0),
            )
            .map_err(storage_err)?;

        Ok(format!("{voucher_type}-{year:04}{month:02}-{seq:04}"))
    }

    fn record_audit(
        &mut self,
        company_id: Option<CompanyId>,
        actor: UserId,
        action: &str,
        entity_type: &str,
        entity_id: &str,
        details: &str,
    ) -> Result<(), AppError> {
        let id = Uuid::new_v4().to_string();
        let cid = company_id.map(|c| c.0.to_string());
        let actor_str = actor.0.to_string();
        let now = self.clock.now_rfc3339();
        append_audit_in_tx(
            self.tx,
            &id,
            cid.as_deref(),
            &actor_str,
            action,
            entity_type,
            entity_id,
            details,
            &now,
        )
        .map_err(storage_err)
    }

    fn get_company_config(
        &self,
        company_id: CompanyId,
    ) -> Result<Option<CompanyGlConfig>, AppError> {
        let row: Option<(String, String, Option<String>)> = self
            .tx
            .query_row(
                "SELECT regime, functional_currency, approval_threshold
                 FROM company_gl_config WHERE company_id = ?1",
                params![company_id.0.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(storage_err)?;

        let Some((regime_str, currency, thresh_str)) = row else {
            return Ok(None);
        };
        let regime = match regime_str.as_str() {
            "TT99_2025" => AccountingRegime::Tt99_2025,
            "TT133_2016" => AccountingRegime::Tt133_2016,
            other => return Err(AppError::Storage(format!("unknown regime: {other}"))),
        };
        let approval_threshold = thresh_str.as_deref().map(parse_money).transpose()?;
        Ok(Some(CompanyGlConfig {
            company_id,
            regime,
            functional_currency: currency,
            approval_threshold,
        }))
    }

    fn account_exists(&self, company_id: CompanyId, account_code: &str) -> Result<bool, AppError> {
        let exists: Option<i64> = self
            .tx
            .query_row(
                "SELECT 1 FROM accounts WHERE company_id = ?1 AND code = ?2",
                params![company_id.0.to_string(), account_code],
                |r| r.get(0),
            )
            .optional()
            .map_err(storage_err)?;
        Ok(exists.is_some())
    }

    fn get_period(
        &self,
        company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<Option<StoredPeriod>, AppError> {
        let row: Option<(i64, Option<String>, Option<String>)> = self
            .tx
            .query_row(
                "SELECT is_closed, closed_by, closed_at FROM accounting_periods
                 WHERE company_id = ?1 AND year = ?2 AND month = ?3",
                params![company_id.0.to_string(), year, i64::from(month)],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(storage_err)?;

        let Some((is_closed, closed_by_str, closed_at)) = row else {
            return Ok(None);
        };
        let mut period = AccountingPeriod::open(year, month)?;
        if is_closed == 1 {
            period = period.close()?;
        }
        Ok(Some(StoredPeriod {
            company_id,
            period,
            closed_by: closed_by_str
                .as_deref()
                .map(parse_uuid)
                .transpose()?
                .map(UserId),
            closed_at,
        }))
    }

    fn insert_bank_account(&mut self, account: &StoredBankAccount) -> Result<(), AppError> {
        bank::insert_bank_account(self.tx, account)
    }

    fn get_bank_account(
        &self,
        company_id: CompanyId,
        bank_account_id: BankAccountId,
    ) -> Result<Option<StoredBankAccount>, AppError> {
        bank::get_bank_account(self.tx, company_id, bank_account_id)
    }

    fn list_bank_accounts(
        &self,
        company_id: CompanyId,
    ) -> Result<Vec<StoredBankAccount>, AppError> {
        bank::list_bank_accounts(self.tx, company_id)
    }

    fn get_gl_account_balance(
        &self,
        company_id: CompanyId,
        account_code: &str,
    ) -> Result<Money, AppError> {
        vouchers::get_gl_account_balance(self.tx, company_id, account_code)
    }

    fn sum_posted_cash_to_supplier_on_date(
        &self,
        company_id: CompanyId,
        supplier_tax_code: &str,
        posting_date: &str,
    ) -> Result<Money, AppError> {
        vouchers::sum_posted_cash_to_supplier_on_date(
            self.tx,
            company_id,
            supplier_tax_code,
            posting_date,
        )
    }

    fn is_voucher_matched(
        &self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
    ) -> Result<bool, AppError> {
        vouchers::is_voucher_matched(self.tx, company_id, cash_voucher_id)
    }

    fn insert_cash_voucher(&mut self, voucher: &StoredCashVoucher) -> Result<(), AppError> {
        vouchers::insert_cash_voucher(self.tx, voucher)
    }

    fn get_cash_voucher(
        &self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
    ) -> Result<Option<StoredCashVoucher>, AppError> {
        vouchers::get_cash_voucher(self.tx, company_id, cash_voucher_id)
    }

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
    ) -> Result<(), AppError> {
        vouchers::update_cash_voucher_posted(
            self.tx,
            company_id,
            cash_voucher_id,
            gl_voucher_id,
            voucher_number,
            checker_id,
            posted_at,
            vat_deductible,
            cit_deductible,
            compliance_reason,
        )
    }

    fn update_cash_voucher_voided(
        &mut self,
        company_id: CompanyId,
        cash_voucher_id: CashVoucherId,
        voided_by: UserId,
        reason: &str,
        voided_at: &str,
    ) -> Result<(), AppError> {
        vouchers::update_cash_voucher_voided(
            self.tx,
            company_id,
            cash_voucher_id,
            voided_by,
            reason,
            voided_at,
        )
    }

    fn insert_posted_gl_voucher(&mut self, voucher: &StoredVoucher) -> Result<(), AppError> {
        vouchers::insert_posted_gl_voucher(self.tx, voucher)
    }

    fn mark_gl_voucher_voided(
        &mut self,
        company_id: CompanyId,
        voucher_id: VoucherId,
        voided_by: UserId,
        reason: &str,
        voided_at: &str,
    ) -> Result<(), AppError> {
        vouchers::mark_gl_voucher_voided(
            self.tx, company_id, voucher_id, voided_by, reason, voided_at,
        )
    }

    fn insert_statement_lines(
        &mut self,
        lines: &[StoredBankStatementLine],
    ) -> Result<(), AppError> {
        bank::insert_statement_lines(self.tx, lines)
    }

    fn list_unmatched_statement_lines(
        &self,
        company_id: CompanyId,
        bank_account_id: BankAccountId,
    ) -> Result<Vec<StoredBankStatementLine>, AppError> {
        bank::list_unmatched_statement_lines(self.tx, company_id, bank_account_id)
    }

    fn list_unmatched_posted_bank_vouchers(
        &self,
        company_id: CompanyId,
        bank_account_id: BankAccountId,
    ) -> Result<Vec<StoredCashVoucher>, AppError> {
        bank::list_unmatched_posted_bank_vouchers(self.tx, company_id, bank_account_id)
    }

    fn mark_statement_matched(
        &mut self,
        company_id: CompanyId,
        statement_line_id: BankStatementLineId,
        cash_voucher_id: CashVoucherId,
    ) -> Result<(), AppError> {
        bank::mark_statement_matched(self.tx, company_id, statement_line_id, cash_voucher_id)
    }
}
