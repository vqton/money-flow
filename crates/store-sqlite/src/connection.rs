//! SQLite connection configuration enforcing WAL, `synchronous=FULL`, and `foreign_keys=ON`.

use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::StoreError;

/// SQLite connection settings (`ADR-0009`).
#[derive(Debug, Clone, Copy)]
pub struct SqliteConfig {
    /// Busy timeout in milliseconds (`BUSY_TIMEOUT_MS`).
    pub busy_timeout_ms: u64,
}

impl Default for SqliteConfig {
    fn default() -> Self {
        Self {
            busy_timeout_ms: 5_000,
        }
    }
}

/// Opens a SQLite connection at `path` and applies mandatory safety PRAGMAs.
pub fn open_connection(path: &Path, cfg: &SqliteConfig) -> Result<Connection, StoreError> {
    let conn = Connection::open(path)?;
    configure_connection(&conn, cfg)?;
    Ok(conn)
}

/// Applies `WAL`, `synchronous=FULL`, `foreign_keys=ON`, and `busy_timeout` on `conn`.
pub fn configure_connection(conn: &Connection, cfg: &SqliteConfig) -> Result<(), StoreError> {
    conn.busy_timeout(Duration::from_millis(cfg.busy_timeout_ms))?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = FULL;
         PRAGMA foreign_keys = ON;",
    )?;
    Ok(())
}
