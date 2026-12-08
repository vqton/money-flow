//! SQLite implementation of `app::gl::ports::{GlUnitOfWork, GlTx}` (`SPEC-GL-001`).

use std::sync::Arc;

use app::error::AppError;
use app::gl::ports::{
    CompanyGlConfig, GlTx, GlUnitOfWork, StoredPeriod, StoredVoucher, StoredVoucherLine,
};
use app::ports::Clock;
use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::gl::period::AccountingPeriod;
use domain::{CompanyId, Money, UserId, VoucherId};
use rusqlite::{OptionalExtension, Transaction, params};
use uuid::Uuid;

use crate::StoreError;
use crate::audit::append_audit_in_tx;
pub use crate::gl_trial_balance::{default_coa_seed, read_trial_balance};
use crate::pool::ClientPool;

/// SQLite-backed [`GlUnitOfWork`] executing each GL mutation inside `BEGIN IMMEDIATE`.
pub struct SqliteGlUnitOfWork {
    pool: Arc<ClientPool>,
    clock: Arc<dyn Clock>,
}

impl SqliteGlUnitOfWork {
    /// Creates a [`SqliteGlUnitOfWork`] backed by `pool` and server `clock`.
    #[must_use]
    pub fn new(pool: Arc<ClientPool>, clock: Arc<dyn Clock>) -> Self {
        Self { pool, clock }
    }
}

impl GlUnitOfWork for SqliteGlUnitOfWork {
    fn execute<T, F>(&self, company_id: CompanyId, f: F) -> Result<T, AppError>
    where
        F: FnOnce(&mut dyn GlTx) -> Result<T, AppError> + Send + 'static,
        T: Send + 'static,
    {
        let writer = self
            .pool
            .writer(&company_id.0.to_string())
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let clock = Arc::clone(&self.clock);

        writer
            .write_immediate(move |tx| {
                let mut gl_tx = SqliteGlTx { tx, clock };
                f(&mut gl_tx).map_err(|e| StoreError::ChecksumMismatch {
                    version: -1,
                    name: "app_error".to_owned(),
                    expected: String::new(),
                    actual: e.to_string(),
                })
            })
            .map_err(|e| AppError::Storage(e.to_string()))
    }
}

struct SqliteGlTx<'a> {
    tx: &'a Transaction<'a>,
    clock: Arc<dyn Clock>,
}

fn storage_err(err: impl std::fmt::Display) -> AppError {
    AppError::Storage(err.to_string())
}

fn parse_money(raw: &str) -> Result<Money, AppError> {
    Money::parse_exact(raw).map_err(AppError::from)
}

fn parse_uuid(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(storage_err)
}

impl GlTx for SqliteGlTx<'_> {
    fn next_voucher_id(&mut self) -> Result<VoucherId, AppError> {
        Ok(VoucherId(Uuid::new_v4()))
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

    fn insert_voucher(&mut self, voucher: &StoredVoucher) -> Result<(), AppError> {
        let vid = voucher.id.0.to_string();
        let cid = voucher.company_id.0.to_string();
        self.tx
            .execute(
                "INSERT INTO vouchers (id, company_id, voucher_type, voucher_number, period_year, period_month, posting_date, description, status, intercompany, maker_id, created_at)
                 VALUES (?1, ?2, ?3, NULL, ?4, ?5, ?6, ?7, 'DRAFT', ?8, ?9, ?10)",
                params![
                    vid,
                    cid,
                    voucher.voucher_type,
                    voucher.period_year,
                    i64::from(voucher.period_month),
                    voucher.posting_date,
                    voucher.description,
                    i64::from(voucher.intercompany),
                    voucher.maker_id.0.to_string(),
                    voucher.created_at
                ],
            )
            .map_err(storage_err)?;

        for line in &voucher.lines {
            self.tx
                .execute(
                    "INSERT INTO voucher_lines (voucher_id, company_id, line_no, account_code, currency_code, orig_amount, fx_rate, debit, credit, dim_dept, dim_project, branch_id)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                    params![
                        vid,
                        cid,
                        i64::from(line.line_no),
                        line.account_code,
                        line.currency_code,
                        line.orig_amount.to_string(),
                        line.fx_rate.to_string(),
                        line.debit.to_string(),
                        line.credit.to_string(),
                        line.dim_dept,
                        line.dim_project,
                        line.branch_id
                    ],
                )
                .map_err(storage_err)?;
        }
        Ok(())
    }

    fn get_voucher(
        &self,
        company_id: CompanyId,
        voucher_id: VoucherId,
    ) -> Result<Option<StoredVoucher>, AppError> {
        type VoucherRow = (
            String,
            Option<String>,
            i32,
            i64,
            String,
            String,
            String,
            i64,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
            Option<String>,
        );
        let vid = voucher_id.0.to_string();
        let cid = company_id.0.to_string();
        let row: Option<VoucherRow> = self
            .tx
            .query_row(
                "SELECT voucher_type, voucher_number, period_year, period_month, posting_date, description, status, intercompany, maker_id, checker_id, voided_by, void_reason, created_at, posted_at, voided_at
                 FROM vouchers WHERE id = ?1 AND company_id = ?2",
                params![vid, cid],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                        r.get(9)?,
                        r.get(10)?,
                        r.get(11)?,
                        r.get(12)?,
                        r.get(13)?,
                        r.get(14)?,
                    ))
                },
            )
            .optional()
            .map_err(storage_err)?;

        let Some((
            voucher_type,
            voucher_number,
            period_year,
            period_month,
            posting_date,
            description,
            status_str,
            intercompany,
            maker_str,
            checker_str,
            voided_by_str,
            void_reason,
            created_at,
            posted_at,
            voided_at,
        )) = row
        else {
            return Ok(None);
        };

        let status = match status_str.as_str() {
            "DRAFT" => VoucherStatus::Draft,
            "POSTED" => VoucherStatus::Posted {
                voucher_number: voucher_number.unwrap_or_default(),
            },
            "VOIDED" => VoucherStatus::Voided {
                voucher_number: voucher_number.unwrap_or_default(),
                reason: void_reason.unwrap_or_default(),
            },
            other => return Err(AppError::Storage(format!("unknown status: {other}"))),
        };

        let mut stmt = self
            .tx
            .prepare(
                "SELECT line_no, account_code, currency_code, orig_amount, fx_rate, debit, credit, dim_dept, dim_project, branch_id
                 FROM voucher_lines WHERE voucher_id = ?1 AND company_id = ?2 ORDER BY line_no",
            )
            .map_err(storage_err)?;

        let raw_lines = stmt
            .query_map(params![vid, cid], |r| {
                Ok((
                    r.get::<_, u32>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, Option<String>>(9)?,
                ))
            })
            .map_err(storage_err)?;

        let mut lines = Vec::new();
        for item in raw_lines {
            let (
                line_no,
                account_code,
                currency_code,
                orig_s,
                fx_s,
                debit_s,
                credit_s,
                dim_dept,
                dim_project,
                branch_id,
            ) = item.map_err(storage_err)?;
            lines.push(StoredVoucherLine {
                line_no,
                account_code,
                currency_code,
                orig_amount: parse_money(&orig_s)?,
                fx_rate: parse_money(&fx_s)?,
                debit: parse_money(&debit_s)?,
                credit: parse_money(&credit_s)?,
                dim_dept,
                dim_project,
                branch_id,
            });
        }

        Ok(Some(StoredVoucher {
            id: voucher_id,
            company_id,
            voucher_type,
            period_year,
            period_month: u8::try_from(period_month).map_err(storage_err)?,
            posting_date,
            description,
            status,
            intercompany: intercompany == 1,
            maker_id: UserId(parse_uuid(&maker_str)?),
            checker_id: checker_str
                .as_deref()
                .map(parse_uuid)
                .transpose()?
                .map(UserId),
            voided_by: voided_by_str
                .as_deref()
                .map(parse_uuid)
                .transpose()?
                .map(UserId),
            created_at,
            posted_at,
            voided_at,
            lines,
        }))
    }

    fn mark_voucher_posted(
        &mut self,
        company_id: CompanyId,
        voucher_id: VoucherId,
        voucher_number: &str,
        checker_id: UserId,
        posted_at: &str,
    ) -> Result<(), AppError> {
        self.tx
            .execute(
                "UPDATE vouchers SET status = 'POSTED', voucher_number = ?3, checker_id = ?4, posted_at = ?5
                 WHERE id = ?1 AND company_id = ?2 AND status = 'DRAFT'",
                params![
                    voucher_id.0.to_string(),
                    company_id.0.to_string(),
                    voucher_number,
                    checker_id.0.to_string(),
                    posted_at
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }

    fn mark_voucher_voided(
        &mut self,
        company_id: CompanyId,
        voucher_id: VoucherId,
        voided_by: UserId,
        reason: &str,
        voided_at: &str,
    ) -> Result<(), AppError> {
        self.tx
            .execute(
                "UPDATE vouchers SET status = 'VOIDED', voided_by = ?3, void_reason = ?4, voided_at = ?5
                 WHERE id = ?1 AND company_id = ?2 AND status = 'POSTED'",
                params![
                    voucher_id.0.to_string(),
                    company_id.0.to_string(),
                    voided_by.0.to_string(),
                    reason,
                    voided_at
                ],
            )
            .map_err(storage_err)?;
        Ok(())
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

    fn save_period(&mut self, period: &StoredPeriod) -> Result<(), AppError> {
        self.tx
            .execute(
                "INSERT INTO accounting_periods (company_id, year, month, is_closed, closed_by, closed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(company_id, year, month) DO UPDATE SET
                    is_closed = excluded.is_closed,
                    closed_by = excluded.closed_by,
                    closed_at = excluded.closed_at",
                params![
                    period.company_id.0.to_string(),
                    period.period.year,
                    i64::from(period.period.month),
                    i64::from(period.period.is_closed),
                    period.closed_by.map(|u| u.0.to_string()),
                    period.closed_at
                ],
            )
            .map_err(storage_err)?;
        Ok(())
    }
}

/// Seeds `company_gl_config` and initial COA `accounts` in `{company_id}.db`.
pub fn seed_company_gl(
    pool: &ClientPool,
    company_id: CompanyId,
    regime: AccountingRegime,
    functional_currency: &str,
    approval_threshold: Option<Money>,
    accounts: &[(&str, &str, &str)],
) -> Result<(), StoreError> {
    let cid = company_id.0.to_string();
    let regime_str = match regime {
        AccountingRegime::Tt99_2025 => "TT99_2025",
        AccountingRegime::Tt133_2016 => "TT133_2016",
    }
    .to_owned();
    let currency = functional_currency.to_owned();
    let thresh = approval_threshold.map(|m| m.to_string());
    let owned_accounts: Vec<(String, String, String)> = accounts
        .iter()
        .map(|(c, n, nb)| ((*c).to_owned(), (*n).to_owned(), (*nb).to_owned()))
        .collect();

    let writer = pool.writer(&cid)?;
    writer.write_immediate(move |tx| {
        tx.execute(
            "INSERT OR REPLACE INTO company_gl_config (company_id, regime, functional_currency, approval_threshold)
             VALUES (?1, ?2, ?3, ?4)",
            params![cid, regime_str, currency, thresh],
        )?;
        for (code, name, nb) in owned_accounts {
            tx.execute(
                "INSERT OR IGNORE INTO accounts (company_id, code, name, normal_balance)
                 VALUES (?1, ?2, ?3, ?4)",
                params![cid, code, name, nb],
            )?;
        }
        Ok(())
    })
}
