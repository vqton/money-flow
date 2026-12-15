//! Maintenance CLI operations (`migrate`, `backup`, `integrity-check`, `seed-demo`).

pub mod cli;
pub mod seed_demo;

pub use seed_demo::{DEMO_COMPANY_ID, run_seed_demo};

use std::path::{Path, PathBuf};

use store_sqlite::StoreError;
use store_sqlite::backup::backup_database;
use store_sqlite::connection::{SqliteConfig, open_connection};
use store_sqlite::migrate::{CLIENT_MIGRATIONS, run_migrations};
use store_sqlite::registry::RegistryStore;
use thiserror::Error;

/// CLI maintenance errors.
#[derive(Debug, Error)]
pub enum ToolsError {
    /// Storage or SQLite failure.
    #[error("storage error: {0}")]
    Store(#[from] StoreError),
    /// Filesystem I/O failure.
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}

fn list_client_dbs(client_dir: &Path) -> Result<Vec<PathBuf>, ToolsError> {
    if !client_dir.exists() {
        return Ok(Vec::new());
    }
    let mut dbs = Vec::new();
    for entry in std::fs::read_dir(client_dir)? {
        let path = entry?.path();
        if path.extension().and_then(|e| e.to_str()) == Some("db") {
            dbs.push(path);
        }
    }
    dbs.sort();
    Ok(dbs)
}

/// Runs embedded migrations on `registry.db` and all `*.db` files in `client_dir`.
pub fn run_migrate(registry_path: &Path, client_dir: &Path) -> Result<usize, ToolsError> {
    if let Some(parent) = registry_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let cfg = SqliteConfig::default();
    let _reg = RegistryStore::open(registry_path, &cfg)?;
    let mut count = 1usize;

    for db_path in list_client_dbs(client_dir)? {
        let mut conn = open_connection(&db_path, &cfg)?;
        run_migrations(&mut conn, &CLIENT_MIGRATIONS)?;
        count += 1;
    }
    Ok(count)
}

/// Runs online `VACUUM INTO` backups for `registry.db` and all client DBs into `backup_dir`.
pub fn run_backup(
    registry_path: &Path,
    client_dir: &Path,
    backup_dir: &Path,
) -> Result<Vec<(PathBuf, String)>, ToolsError> {
    std::fs::create_dir_all(backup_dir)?;
    let cfg = SqliteConfig::default();
    let mut results = Vec::new();

    if registry_path.exists() {
        let dst = backup_dir.join("registry.db");
        let sha = backup_database(registry_path, &dst, &cfg)?;
        results.push((dst, sha));
    }
    for db_path in list_client_dbs(client_dir)? {
        if let Some(name) = db_path.file_name() {
            let dst = backup_dir.join(name);
            let sha = backup_database(&db_path, &dst, &cfg)?;
            results.push((dst, sha));
        }
    }
    Ok(results)
}

/// Runs `PRAGMA integrity_check` on `registry.db` and all client DBs.
pub fn run_integrity_check(registry_path: &Path, client_dir: &Path) -> Result<usize, ToolsError> {
    let cfg = SqliteConfig::default();
    let mut checked = 0usize;

    let mut targets = Vec::new();
    if registry_path.exists() {
        targets.push(registry_path.to_path_buf());
    }
    targets.extend(list_client_dbs(client_dir)?);

    for path in targets {
        let conn = open_connection(&path, &cfg)?;
        let res: String = conn
            .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
            .map_err(StoreError::from)?;
        if res != "ok" {
            return Err(ToolsError::Store(StoreError::IntegrityCheckFailed(res)));
        }
        checked += 1;
    }
    Ok(checked)
}
