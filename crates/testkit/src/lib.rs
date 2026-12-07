//! Dev-only test helpers: temporary SQLite DB paths, fixtures, and crash/clock simulators.

use std::path::PathBuf;

use tempfile::TempDir;

/// Holds a temporary directory and SQLite database path for isolated integration tests.
pub struct TempDb {
    _dir: TempDir,
    /// Full path to the temporary SQLite file.
    pub path: PathBuf,
}

/// Creates a new temporary directory containing an uninitialized `test.db` path.
pub fn temp_db() -> std::io::Result<TempDb> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("test.db");
    Ok(TempDb { _dir: dir, path })
}
