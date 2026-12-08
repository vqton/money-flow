//! SQLite implementation of `app::gl::ports::{GlUnitOfWork, GlTx}` (`SPEC-GL-001`).

mod tx;

use std::sync::{Arc, Mutex};

use app::error::AppError;
use app::gl::ports::{GlTx, GlUnitOfWork};
use app::ports::Clock;
use domain::gl::account::AccountingRegime;
use domain::{CompanyId, Money};
use rusqlite::params;

use crate::StoreError;
pub use crate::gl_trial_balance::{default_coa_seed, read_trial_balance};
use crate::pool::ClientPool;
use tx::SqliteGlTx;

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
        let captured: Arc<Mutex<Option<AppError>>> = Arc::new(Mutex::new(None));
        let captured_tx = Arc::clone(&captured);

        let res = writer.write_immediate(move |tx| {
            let mut gl_tx = SqliteGlTx { tx, clock };
            match f(&mut gl_tx) {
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
