//! SQLite persistence adapter (`rusqlite`, DB-per-client, single writer actor, embedded migrations).

pub mod ap_repo;
pub mod ar_repo;
pub mod audit;
pub mod audit_repo;
pub mod backup;
pub mod bank_reconcile_repo;
pub mod cash;
pub mod close_practice_repo;
pub mod connection;
pub mod einv_repo;
pub mod gl;
pub mod gl_trial_balance;
pub mod inv_fa_cost_repo;
pub mod master_data_repo;
pub mod migrate;
pub mod pool;
pub mod pool_repos;
pub mod registry;
pub mod regulatory_repo;
pub mod setup_reports_repo;
pub mod sync;
pub mod tax_pay_repo;
pub mod writer;

use thiserror::Error;

/// Persistence adapter errors.
#[derive(Debug, Error)]
pub enum StoreError {
    /// Underlying SQLite failure.
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    /// Migration checksum mismatch on an already-applied version.
    #[error("migration v{version} ({name}) checksum mismatch: expected {expected}, found {actual}")]
    ChecksumMismatch {
        /// Migration version number.
        version: i64,
        /// Migration name.
        name: String,
        /// Recorded SHA-256 checksum in `schema_version`.
        expected: String,
        /// Current SHA-256 checksum of embedded SQL.
        actual: String,
    },

    /// Writer actor channel closed unexpectedly.
    #[error("writer actor channel closed")]
    WriterClosed,

    /// Shared group `COMMIT` (or `BEGIN IMMEDIATE`) failed, so no write in the batch is durable.
    #[error("group commit failed: {0}")]
    GroupCommitFailed(String),

    /// Network share / UNC paths are forbidden for SQLite databases (`AGENTS.md` §4.9).
    #[error("network share / UNC paths are forbidden for SQLite databases")]
    NetworkPathForbidden,

    /// Invalid tenant company UUID.
    #[error("invalid company_id '{0}'")]
    InvalidCompanyId(String),

    /// SQLite `PRAGMA integrity_check` returned a non-ok result.
    #[error("sqlite integrity_check failed: {0}")]
    IntegrityCheckFailed(String),
}
