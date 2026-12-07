//! Central `registry.db` store stub (`P1` will implement users, sessions, and client routing).

use std::path::Path;

use rusqlite::Connection;

use crate::StoreError;
use crate::connection::{SqliteConfig, open_connection};
use crate::migrate::{REGISTRY_MIGRATIONS, run_migrations};

/// Handle to the central `registry.db` SQLite database.
pub struct RegistryStore {
    conn: Connection,
}

impl RegistryStore {
    /// Opens `registry.db` at `path` and applies `REGISTRY_MIGRATIONS`.
    pub fn open(path: &Path, cfg: &SqliteConfig) -> Result<Self, StoreError> {
        let mut conn = open_connection(path, cfg)?;
        run_migrations(&mut conn, REGISTRY_MIGRATIONS)?;
        Ok(Self { conn })
    }

    /// Returns a reference to the underlying connection.
    #[must_use]
    pub const fn connection(&self) -> &Connection {
        &self.conn
    }
}
