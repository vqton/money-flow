//! Central `registry.db` store (`SPEC-FND-001`).

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use crate::StoreError;
use crate::connection::{SqliteConfig, open_connection};
use crate::migrate::{REGISTRY_MIGRATIONS, run_migrations};

/// Registered tenant company record in `registry.db`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanyRecord {
    /// Canonical UUID string.
    pub id: String,
    /// Short unique company code (e.g., `PILOT-01`).
    pub code: String,
    /// Company display name.
    pub name: String,
    /// Isolated SQLite filename (`{id}.db`).
    pub db_filename: String,
    /// Lifecycle status (`ACTIVE`, `SUSPENDED`, `ARCHIVED`).
    pub status: String,
    /// Current schema version.
    pub schema_version: i64,
    /// Server-assigned UTC creation timestamp.
    pub created_at: String,
}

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

    /// Registers a new tenant company in `registry.db`.
    pub fn register_company(
        &self,
        id: &str,
        code: &str,
        name: &str,
        created_at: &str,
    ) -> Result<(), StoreError> {
        let db_filename = format!("{id}.db");
        self.conn.execute(
            "INSERT INTO companies (id, code, name, db_filename, status, schema_version, created_at)
             VALUES (?1, ?2, ?3, ?4, 'ACTIVE', 2, ?5)",
            params![id, code, name, db_filename, created_at],
        )?;
        Ok(())
    }

    /// Looks up a company by `id`.
    pub fn find_company(&self, id: &str) -> Result<Option<CompanyRecord>, StoreError> {
        self.conn
            .query_row(
                "SELECT id, code, name, db_filename, status, schema_version, created_at
                 FROM companies WHERE id = ?1",
                params![id],
                |r| {
                    Ok(CompanyRecord {
                        id: r.get(0)?,
                        code: r.get(1)?,
                        name: r.get(2)?,
                        db_filename: r.get(3)?,
                        status: r.get(4)?,
                        schema_version: r.get(5)?,
                        created_at: r.get(6)?,
                    })
                },
            )
            .optional()
            .map_err(StoreError::from)
    }

    /// Lists all registered companies ordered by `code`.
    pub fn list_companies(&self) -> Result<Vec<CompanyRecord>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, code, name, db_filename, status, schema_version, created_at
             FROM companies ORDER BY code",
        )?;
        let rows = stmt
            .query_map([], |r| {
                Ok(CompanyRecord {
                    id: r.get(0)?,
                    code: r.get(1)?,
                    name: r.get(2)?,
                    db_filename: r.get(3)?,
                    status: r.get(4)?,
                    schema_version: r.get(5)?,
                    created_at: r.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Returns a reference to the underlying connection.
    #[must_use]
    pub const fn connection(&self) -> &Connection {
        &self.conn
    }
}
