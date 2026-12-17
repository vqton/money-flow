//! Online SQLite backup (`VACUUM INTO`), integrity verification, and `restore_epoch` (`SPEC-FND-004`).

use std::path::Path;

use rusqlite::{Connection, Transaction};
use sha2::{Digest, Sha256};

use crate::StoreError;
use crate::connection::{SqliteConfig, open_connection};

/// Creates a consistent online backup at `dst_path` via `VACUUM INTO` on a non-transactional
/// connection, verifies `PRAGMA integrity_check = ok`, and returns the lowercase hex SHA-256 digest.
pub fn backup_database(
    src_path: &Path,
    dst_path: &Path,
    cfg: &SqliteConfig,
) -> Result<String, StoreError> {
    if let Some(parent) = dst_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| StoreError::Sqlite(rusqlite::Error::InvalidPath(e.to_string().into())))?;
    }
    let src_conn = open_connection(src_path, cfg)?;
    let escaped = dst_path.to_string_lossy().replace('\'', "''");
    src_conn.execute_batch(&format!("VACUUM INTO '{escaped}';"))?;
    drop(src_conn);

    let dst_conn = open_connection(dst_path, cfg)?;
    let check: String = dst_conn.query_row("PRAGMA integrity_check;", [], |r| r.get(0))?;
    if check != "ok" {
        return Err(StoreError::IntegrityCheckFailed(check));
    }
    drop(dst_conn);

    let bytes = std::fs::read(dst_path)
        .map_err(|e| StoreError::Sqlite(rusqlite::Error::InvalidPath(e.to_string().into())))?;
    let digest = Sha256::digest(&bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(hex, "{b:02x}");
    }
    Ok(hex)
}

/// Reads `schema_metadata.restore_epoch` from a client DB connection.
pub fn read_restore_epoch(conn: &Connection) -> Result<i64, StoreError> {
    conn.query_row(
        "SELECT restore_epoch FROM schema_metadata WHERE id = 1",
        [],
        |r| r.get(0),
    )
    .map_err(StoreError::from)
}

/// Increments `schema_metadata.restore_epoch` inside an active `BEGIN IMMEDIATE` transaction.
pub fn bump_restore_epoch(tx: &Transaction<'_>) -> Result<i64, StoreError> {
    tx.execute(
        "UPDATE schema_metadata SET restore_epoch = restore_epoch + 1 WHERE id = 1",
        [],
    )?;
    let next: i64 = tx.query_row(
        "SELECT restore_epoch FROM schema_metadata WHERE id = 1",
        [],
        |r| r.get(0),
    )?;
    Ok(next)
}

/// Health metrics for a SQLite database file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbHealthReport {
    /// Whether `PRAGMA integrity_check` returned `ok`.
    pub integrity_ok: bool,
    /// Main database file size in bytes.
    pub db_size_bytes: u64,
    /// Companion `-wal` file size in bytes (0 if absent).
    pub wal_size_bytes: u64,
    /// Highest applied migration version (`schema_migrations`), or `0` if none.
    pub schema_version: i64,
}

/// Checks SQLite database integrity, file/WAL sizes, and schema migration version.
///
/// # Errors
///
/// Returns [`StoreError`] if the database cannot be opened or queried.
pub fn check_db_health(db_path: &Path, cfg: &SqliteConfig) -> Result<DbHealthReport, StoreError> {
    let conn = open_connection(db_path, cfg)?;
    let integrity: String = conn.query_row("PRAGMA integrity_check;", [], |r| r.get(0))?;
    let integrity_ok = integrity.eq_ignore_ascii_case("ok");

    let schema_version: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_version",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let db_size_bytes = std::fs::metadata(db_path).map_or(0, |m| m.len());
    let mut wal_os = db_path.as_os_str().to_os_string();
    wal_os.push("-wal");
    let wal_path = std::path::PathBuf::from(wal_os);
    let wal_size_bytes = std::fs::metadata(&wal_path).map_or(0, |m| m.len());

    Ok(DbHealthReport {
        integrity_ok,
        db_size_bytes,
        wal_size_bytes,
        schema_version,
    })
}
