//! SQLite connection configuration enforcing WAL, `synchronous=FULL`, and `foreign_keys=ON`.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};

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

/// Opens a warmed read-only connection at `path` (`SQLITE_OPEN_READ_ONLY`, no PRAGMA writes).
///
/// The first query on a fresh connection loads the schema and maps the WAL index, which costs
/// tens of milliseconds under concurrent writer fsyncs. A trivial query here moves that one-time
/// cost off the request path.
pub fn open_reader(path: &Path, cfg: &SqliteConfig) -> Result<Connection, StoreError> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(Duration::from_millis(cfg.busy_timeout_ms))?;
    conn.query_row("SELECT COUNT(*) FROM sqlite_master", [], |r| {
        r.get::<_, i64>(0)
    })?;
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
