//! Composition root library for the `money-flow` HTTP server (`apps/server`).

pub mod auth_store;
pub mod dpapi;
pub mod markitdown;
pub mod ops_backends;
pub mod win_service;

use std::env;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use app::AppError;
use app::cash::{CashService, CashUseCases};
use app::gl::{GlService, GlUseCases};
use app::ports::Clock;
use axum::Router;
use domain::CompanyId;
use domain::gl::trial_balance::TrialBalanceRow;
use store_sqlite::cash::SqliteCashUnitOfWork;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::gl::{SqliteGlUnitOfWork, read_trial_balance};
use store_sqlite::pool::ClientPool;
use store_sqlite::registry::RegistryStore;
use thiserror::Error;

use crate::auth_store::RegistryAuthBackend;
use crate::markitdown::{MarkitdownConfig, SubprocessMarkitdownExtractor};

/// Startup and configuration errors for `apps/server`.
#[derive(Debug, Error)]
pub enum ServerError {
    /// Invalid or out-of-range environment configuration.
    #[error("configuration error: {0}")]
    Config(String),
    /// Network or filesystem I/O failure.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    /// SQLite persistence initialization failure.
    #[error("storage error: {0}")]
    Store(#[from] store_sqlite::StoreError),
}

/// 12-factor environment configuration matching `.env.example`.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    /// TCP bind host address (`HOST`, default `127.0.0.1`).
    pub host: String,
    /// TCP bind port (`PORT`, default `3000`).
    pub port: u16,
    /// Root data directory (`DATA_DIR`, default `./data`).
    pub data_dir: String,
    /// Path to central `registry.db` (`REGISTRY_DB_PATH`, default `./data/registry.db`).
    pub registry_db_path: String,
    /// Directory containing isolated per-client SQLite files (`CLIENT_DB_DIR`, default `./data/clients`).
    pub client_db_dir: String,
    /// Directory for database backups (`BACKUP_DIR`, default `./backups`).
    pub backup_dir: String,
    /// Session time-to-live in seconds (`SESSION_TTL`, default `28800`).
    pub session_ttl: u64,
    /// Path to backup/master encryption key (`ENCRYPTION_KEY_PATH`, default `./secrets/master.key`).
    pub encryption_key_path: String,
    /// SQLite busy timeout in milliseconds (`BUSY_TIMEOUT_MS`, default `5000`).
    pub busy_timeout_ms: u64,
    /// Tracing log filter level (`LOG_LEVEL`, default `info`).
    pub log_level: String,
    /// Directory for log output (`LOG_DIR`, default `./logs`).
    pub log_dir: String,
    /// Log output format (`LOG_FORMAT`, default `pretty`).
    pub log_format: String,
    /// First month of the fiscal year in `1..=12` (`FISCAL_YEAR_START_MONTH`, default `1`).
    pub fiscal_year_start_month: u8,
    /// Optional `markitdown` CLI sidecar configuration.
    pub markitdown: MarkitdownConfig,
}

impl ServerConfig {
    /// Loads [`ServerConfig`] from process environment variables.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Config`] if any variable fails parsing or range validation.
    pub fn from_env() -> Result<Self, ServerError> {
        Self::from_lookup(|key| env::var(key).ok())
    }

    /// Loads [`ServerConfig`] from a custom key-lookup closure (for deterministic testing).
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Config`] if any variable fails parsing or range validation.
    pub fn from_lookup<F>(get: F) -> Result<Self, ServerError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let host = get("HOST").unwrap_or_else(|| "127.0.0.1".to_owned());
        let port = parse_lookup(&get, "PORT", 3000_u16)?;
        let data_dir = get("DATA_DIR").unwrap_or_else(|| "./data".to_owned());
        let registry_db_path =
            get("REGISTRY_DB_PATH").unwrap_or_else(|| "./data/registry.db".to_owned());
        let client_db_dir = get("CLIENT_DB_DIR").unwrap_or_else(|| "./data/clients".to_owned());
        let backup_dir = get("BACKUP_DIR").unwrap_or_else(|| "./backups".to_owned());
        let session_ttl = parse_lookup(&get, "SESSION_TTL", 28_800_u64)?;
        let encryption_key_path =
            get("ENCRYPTION_KEY_PATH").unwrap_or_else(|| "./secrets/master.key".to_owned());
        let busy_timeout_ms = parse_lookup(&get, "BUSY_TIMEOUT_MS", 5_000_u64)?;
        let log_level = get("LOG_LEVEL").unwrap_or_else(|| "info".to_owned());
        let log_dir = get("LOG_DIR").unwrap_or_else(|| "./logs".to_owned());
        let log_format = get("LOG_FORMAT").unwrap_or_else(|| "pretty".to_owned());
        let fiscal_year_start_month = parse_lookup(&get, "FISCAL_YEAR_START_MONTH", 1_u8)?;
        let markitdown_defaults = MarkitdownConfig::default();
        let markitdown = MarkitdownConfig {
            enabled: parse_lookup(&get, "MARKITDOWN_ENABLED", markitdown_defaults.enabled)?,
            bin: get("MARKITDOWN_BIN").unwrap_or(markitdown_defaults.bin),
            timeout_ms: parse_lookup(
                &get,
                "MARKITDOWN_TIMEOUT_MS",
                markitdown_defaults.timeout_ms,
            )?,
            max_bytes: parse_lookup(&get, "MARKITDOWN_MAX_BYTES", markitdown_defaults.max_bytes)?,
        };

        if !(1..=12).contains(&fiscal_year_start_month) {
            return Err(ServerError::Config(
                "FISCAL_YEAR_START_MONTH must be between 1 and 12".to_owned(),
            ));
        }

        Ok(Self {
            host,
            port,
            data_dir,
            registry_db_path,
            client_db_dir,
            backup_dir,
            session_ttl,
            encryption_key_path,
            busy_timeout_ms,
            log_level,
            log_dir,
            log_format,
            fiscal_year_start_month,
            markitdown,
        })
    }

    /// Parses `host:port` into a socket bind address.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Config`] if `host:port` is not a valid [`SocketAddr`].
    pub fn socket_addr(&self) -> Result<SocketAddr, ServerError> {
        format!("{}:{}", self.host, self.port)
            .parse()
            .map_err(|e| ServerError::Config(format!("invalid bind address: {e}")))
    }
}

fn parse_lookup<F, T>(get: &F, key: &str, default: T) -> Result<T, ServerError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match get(key) {
        Some(raw) => raw
            .parse::<T>()
            .map_err(|e| ServerError::Config(format!("invalid {key}='{raw}': {e}"))),
        None => Ok(default),
    }
}

/// Server wall-clock adapter formatting UTC RFC-3339 (`YYYY-MM-DDTHH:MM:SSZ`) timestamps.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_rfc3339(&self) -> String {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format_unix_secs_rfc3339(secs)
    }
}

fn format_unix_secs_rfc3339(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hh = rem / 3_600;
    let mm = (rem % 3_600) / 60;
    let ss = rem % 60;

    // Howard Hinnant's civil_from_days algorithm (days since 1970-01-01).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);

    format!("{year:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

/// SQLite-backed [`api::gl::TrialBalanceBackend`] delegating to `store_sqlite::gl::read_trial_balance`.
pub struct SqliteTrialBalanceBackend {
    pool: Arc<ClientPool>,
}

impl SqliteTrialBalanceBackend {
    /// Constructs a [`SqliteTrialBalanceBackend`] backed by `pool`.
    #[must_use]
    pub fn new(pool: Arc<ClientPool>) -> Self {
        Self { pool }
    }
}

impl api::gl::TrialBalanceBackend for SqliteTrialBalanceBackend {
    fn trial_balance(
        &self,
        company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<Vec<TrialBalanceRow>, AppError> {
        read_trial_balance(&self.pool, company_id, year, month)
    }

    fn list_vouchers(
        &self,
        company_id: CompanyId,
    ) -> Result<Vec<api::gl::VoucherSummaryDto>, AppError> {
        let reader = self
            .pool
            .reader(company_id.as_str())
            .map_err(|_| AppError::Conflict("storage error".to_owned()))?;
        let conn = reader
            .lock()
            .map_err(|_| AppError::Conflict("storage lock error".to_owned()))?;

        // Aggregate voucher_lines totals in Rust using Decimal (Zero-Float Guarantee).
        let mut totals: std::collections::HashMap<
            String,
            (rust_decimal::Decimal, rust_decimal::Decimal),
        > = std::collections::HashMap::new();
        let mut line_stmt = conn
            .prepare("SELECT voucher_id, debit, credit FROM voucher_lines WHERE company_id = ?1")
            .map_err(|e| AppError::Conflict(e.to_string()))?;
        let line_rows = line_stmt
            .query_map([company_id.as_str()], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(|e| AppError::Conflict(e.to_string()))?;
        for row in line_rows {
            let (vid, debit_str, credit_str) =
                row.map_err(|e| AppError::Conflict(e.to_string()))?;
            let debit = debit_str
                .parse::<rust_decimal::Decimal>()
                .unwrap_or_default();
            let credit = credit_str
                .parse::<rust_decimal::Decimal>()
                .unwrap_or_default();
            let entry = totals.entry(vid).or_default();
            entry.0 += debit;
            entry.1 += credit;
        }

        let mut stmt = conn
            .prepare(
                "SELECT v.id, v.voucher_number, v.posting_date, COALESCE(v.description, ''), v.status
                 FROM vouchers v
                 WHERE v.company_id = ?1
                 ORDER BY v.posting_date DESC, v.created_at DESC, v.id DESC
                 LIMIT 200",
            )
            .map_err(|e| AppError::Conflict(e.to_string()))?;
        let rows = stmt
            .query_map([company_id.as_str()], |r| {
                let id_str: String = r.get(0)?;
                let (total_debit, total_credit) = totals.get(&id_str).copied().unwrap_or_default();
                Ok(api::gl::VoucherSummaryDto {
                    id: id_str.parse::<i64>().unwrap_or(0),
                    voucher_no: r.get(1)?,
                    voucher_date: r.get(2)?,
                    description: r.get(3)?,
                    status: r.get(4)?,
                    total_debit: total_debit.to_string(),
                    total_credit: total_credit.to_string(),
                })
            })
            .map_err(|e| AppError::Conflict(e.to_string()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Conflict(e.to_string()))?;
        Ok(rows)
    }
}

/// Builds the full Axum [`Router`] (auth, GL, trial balance, Cash & Bank, and disabled document extractor) from opened stores.
pub fn build_app_from_stores(
    registry: RegistryStore,
    client_pool: Arc<ClientPool>,
    session_ttl: u64,
) -> Router {
    build_app_from_stores_with_markitdown(
        registry,
        client_pool,
        session_ttl,
        MarkitdownConfig::default(),
    )
}

/// Builds the full Axum [`Router`] with explicit [`MarkitdownConfig`].
pub fn build_app_from_stores_with_markitdown(
    registry: RegistryStore,
    client_pool: Arc<ClientPool>,
    session_ttl: u64,
    markitdown_cfg: MarkitdownConfig,
) -> Router {
    let demo_enabled = std::env::var("DEMO_MODE")
        .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1"))
        .unwrap_or(false);
    let auth_backend: Arc<dyn api::auth::AuthBackend> = Arc::new(
        RegistryAuthBackend::new(registry, session_ttl)
            .with_demo_enabled(demo_enabled)
            .with_client_db_dir(client_pool.base_dir()),
    );
    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let gl_uow = SqliteGlUnitOfWork::new(Arc::clone(&client_pool), Arc::clone(&clock));
    let gl_service: Arc<dyn GlUseCases> = Arc::new(GlService::new(gl_uow, Arc::clone(&clock)));
    let trial_balance: Arc<dyn api::gl::TrialBalanceBackend> =
        Arc::new(SqliteTrialBalanceBackend::new(Arc::clone(&client_pool)));
    let cash_uow = SqliteCashUnitOfWork::new(Arc::clone(&client_pool), Arc::clone(&clock));
    let cash_service: Arc<dyn CashUseCases> =
        Arc::new(CashService::new(cash_uow, Arc::clone(&clock)));
    let extractor: Arc<dyn app::ports::DocumentTextExtractor> =
        Arc::new(SubprocessMarkitdownExtractor::new(markitdown_cfg));
    let module_repo = Arc::new(store_sqlite::pool_repos::PoolModuleRepo {
        pool: Arc::clone(&client_pool),
    });
    let module_audit = Arc::new(store_sqlite::pool_repos::PoolAuditSink {
        pool: Arc::clone(&client_pool),
    });

    api::router_with_gl_reports_cash_and_documents(
        Arc::clone(&auth_backend),
        gl_service,
        trial_balance,
        cash_service,
        extractor,
    )
    .merge(api::ap::ap_router(api::ap::ApApiState {
        auth: Arc::clone(&auth_backend),
        repo: Arc::clone(&module_repo),
        audit: Arc::clone(&module_audit),
    }))
    .merge(api::ar::ar_router(api::ar::ArApiState {
        auth: Arc::clone(&auth_backend),
        repo: Arc::clone(&module_repo),
        audit: Arc::clone(&module_audit),
    }))
    .merge(api::setup_reports::setup_reports_router(
        api::setup_reports::SetupReportsState {
            auth: Arc::clone(&auth_backend),
            repo: Arc::clone(&module_repo),
            audit: Arc::clone(&module_audit),
        },
    ))
    .merge(api::master_data::master_data_router(
        Arc::clone(&auth_backend),
        Arc::new(ops_backends::MasterDataAdapter(
            store_sqlite::master_data_repo::SqliteMasterDataRepo::new(
                Arc::clone(&client_pool),
                Arc::clone(&clock),
            ),
        )),
    ))
    .merge(api::bank_reconcile::bank_reconcile_router(
        Arc::clone(&auth_backend),
        Arc::new(ops_backends::BankReconcileAdapter(
            store_sqlite::bank_reconcile_repo::SqliteBankReconcileRepo::new(
                Arc::clone(&client_pool),
                Arc::clone(&clock),
            ),
        )),
    ))
    .merge(api::audit_logs::audit_logs_router(
        Arc::clone(&auth_backend),
        Arc::new(ops_backends::AuditLogsAdapter(
            store_sqlite::audit_repo::SqliteAuditRepo::new(Arc::clone(&client_pool)),
        )),
    ))
    .merge(api::inv_fa_cost::inv_fa_cost_router(
        api::inv_fa_cost::InvFaCostState {
            auth: Arc::clone(&auth_backend),
            repo: Arc::clone(&module_repo),
            audit: Arc::clone(&module_audit),
        },
    ))
    .merge(api::tax_pay::tax_pay_router(api::tax_pay::TaxPayState {
        auth: Arc::clone(&auth_backend),
        repo: Arc::clone(&module_repo),
        audit: Arc::clone(&module_audit),
    }))
    .merge(api::close_practice::close_practice_router(
        api::close_practice::ClosePracticeState {
            auth: Arc::clone(&auth_backend),
            repo: Arc::clone(&module_repo),
            audit: Arc::clone(&module_audit),
        },
    ))
    .merge(api::einv::einv_router(api::einv::EInvState {
        auth: auth_backend,
        repo: module_repo,
        audit: module_audit,
    }))
}

/// Opens `RegistryStore` and `ClientPool` from `cfg` and returns the wired Axum [`Router`].
///
/// # Errors
///
/// Returns [`ServerError::Store`] if SQLite initialization or migrations fail.
pub fn build_app_router(cfg: &ServerConfig) -> Result<Router, ServerError> {
    let sqlite_cfg = SqliteConfig {
        busy_timeout_ms: cfg.busy_timeout_ms,
    };
    let registry = RegistryStore::open(Path::new(&cfg.registry_db_path), &sqlite_cfg)?;
    let client_pool = Arc::new(ClientPool::new(
        Path::new(&cfg.client_db_dir),
        32,
        sqlite_cfg,
    )?);
    Ok(build_app_from_stores_with_markitdown(
        registry,
        client_pool,
        cfg.session_ttl,
        cfg.markitdown.clone(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn from_lookup_uses_defaults_when_unset() {
        let cfg = ServerConfig::from_lookup(|_| None).expect("default config");
        assert_eq!(cfg.host, "127.0.0.1");
        assert_eq!(cfg.port, 3000);
        assert_eq!(cfg.fiscal_year_start_month, 1);
    }

    #[test]
    fn from_lookup_rejects_invalid_port_and_fiscal_month() {
        let bad_port = BTreeMap::from([("PORT", "not_a_number")]);
        assert!(ServerConfig::from_lookup(|k| bad_port.get(k).map(|v| (*v).to_owned())).is_err());

        let bad_month = BTreeMap::from([("FISCAL_YEAR_START_MONTH", "13")]);
        assert!(ServerConfig::from_lookup(|k| bad_month.get(k).map(|v| (*v).to_owned())).is_err());
    }

    #[test]
    fn system_clock_formats_utc_rfc3339() {
        assert_eq!(format_unix_secs_rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(
            format_unix_secs_rfc3339(1_700_000_000),
            "2023-11-14T22:13:20Z"
        );
        assert_eq!(
            format_unix_secs_rfc3339(1_709_210_096),
            "2024-02-29T12:34:56Z"
        );
        let now = SystemClock.now_rfc3339();
        assert_eq!(now.len(), 20);
        assert!(now.ends_with('Z'));
        assert_eq!(&now[10..11], "T");
    }
}
