//! SQLite persistence adapter (`rusqlite`, DB-per-client, single writer actor, embedded migrations).

pub mod connection;
pub mod migrate;
pub mod registry;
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
}
