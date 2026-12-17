//! Central `registry.db` store (`SPEC-FND-001`).

use std::fmt;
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

/// Registered user record in `registry.db` (`password_hash` redacted in `Debug`).
#[derive(Clone, PartialEq, Eq)]
pub struct UserRecord {
    /// Canonical UUID string.
    pub id: String,
    /// Unique login username.
    pub username: String,
    /// Display name.
    pub display_name: String,
    /// Argon2id PHC password hash.
    pub password_hash: String,
    /// Whether the user account is active.
    pub is_active: bool,
    /// Whether the user is a `SystemAdmin`.
    pub is_system_admin: bool,
}

impl fmt::Debug for UserRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserRecord")
            .field("id", &self.id)
            .field("username", &self.username)
            .field("is_active", &self.is_active)
            .field("is_system_admin", &self.is_system_admin)
            .field("password_hash", &"[REDACTED]")
            .finish()
    }
}

/// Active server session resolved from `registry.db`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRecord {
    /// Session UUID.
    pub id: String,
    /// Authenticated user UUID.
    pub user_id: String,
    /// Expiration UTC RFC-3339 timestamp.
    pub expires_at: String,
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

    /// Returns a shared reference to the underlying `registry.db` connection.
    #[must_use]
    pub fn conn(&self) -> &Connection {
        &self.conn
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
    /// Lists all users (`(id, username, is_system_admin)`).
    pub fn list_users(&self) -> Result<Vec<(String, String, bool)>, StoreError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, username, is_system_admin FROM users ORDER BY id ASC")?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2).unwrap_or(0) != 0,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Updates a user's password hash in `registry.db`.
    pub fn reset_user_password(
        &self,
        user_id: &str,
        password_hash: &str,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE users SET password_hash = ?1 WHERE id = ?2",
            rusqlite::params![password_hash, user_id],
        )?;
        Ok(())
    }

    /// Revokes a user's assignment from a client company.
    pub fn revoke_user_company(&self, user_id: &str, company_id: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "DELETE FROM user_company_roles WHERE user_id = ?1 AND company_id = ?2",
            rusqlite::params![user_id, company_id],
        )?;
        Ok(())
    }

    /// Lists Layer 1 system master data items (optionally filtered by category).
    #[allow(clippy::type_complexity)]
    pub fn list_system_master_data(
        &self,
        category: Option<&str>,
    ) -> Result<Vec<(String, String, String, String, String, String, bool, i64)>, StoreError> {
        let sql = if category.is_some() {
            "SELECT i.category, d.version, i.code, i.name_vi, i.name_en, i.metadata_json, i.is_active, i.sort_order
             FROM system_master_items i
             JOIN system_master_datasets d ON d.category = i.category
             WHERE i.category = ?1
             ORDER BY i.category ASC, i.sort_order ASC, i.code ASC"
        } else {
            "SELECT i.category, d.version, i.code, i.name_vi, i.name_en, i.metadata_json, i.is_active, i.sort_order
             FROM system_master_items i
             JOIN system_master_datasets d ON d.category = i.category
             ORDER BY i.category ASC, i.sort_order ASC, i.code ASC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, i64>(6).unwrap_or(1) != 0,
                r.get::<_, i64>(7)?,
            ))
        };
        let rows = if let Some(cat) = category {
            stmt.query_map([cat], map_row)?
                .collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map([], map_row)?
                .collect::<Result<Vec<_>, _>>()?
        };
        Ok(rows)
    }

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

    /// Creates a user in `registry.db`.
    pub fn create_user(
        &self,
        id: &str,
        username: &str,
        display_name: &str,
        password_hash: &str,
        is_system_admin: bool,
        now_rfc3339: &str,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO users (id, username, display_name, password_hash, is_active, is_system_admin, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 1, ?5, ?6, ?6)",
            params![
                id,
                username,
                display_name,
                password_hash,
                i64::from(is_system_admin),
                now_rfc3339
            ],
        )?;
        Ok(())
    }

    /// Activates or deactivates a user account.
    pub fn set_user_active(&self, user_id: &str, is_active: bool) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE users SET is_active = ?1 WHERE id = ?2",
            params![i64::from(is_active), user_id],
        )?;
        Ok(())
    }

    /// Updates a client company's lifecycle status (`ONBOARDING` | `ACTIVE` | `SUSPENDED` | `TERMINATED`).
    pub fn set_company_status(&self, company_id: &str, status: &str) -> Result<(), StoreError> {
        if !matches!(status, "ONBOARDING" | "ACTIVE" | "SUSPENDED" | "TERMINATED") {
            return Err(StoreError::InvalidCompanyId(status.to_owned()));
        }
        self.conn.execute(
            "UPDATE companies SET status = ?1 WHERE id = ?2",
            params![status, company_id],
        )?;
        Ok(())
    }

    /// Looks up a user by `username`.
    pub fn find_user_by_username(&self, username: &str) -> Result<Option<UserRecord>, StoreError> {
        self.conn
            .query_row(
                "SELECT id, username, display_name, password_hash, is_active, is_system_admin
                 FROM users WHERE username = ?1",
                params![username],
                |r| {
                    Ok(UserRecord {
                        id: r.get(0)?,
                        username: r.get(1)?,
                        display_name: r.get(2)?,
                        password_hash: r.get(3)?,
                        is_active: r.get::<_, i64>(4)? == 1,
                        is_system_admin: r.get::<_, i64>(5)? == 1,
                    })
                },
            )
            .optional()
            .map_err(StoreError::from)
    }

    /// Persists a new session storing only the SHA-256 `token_hash`.
    pub fn create_session(
        &self,
        id: &str,
        user_id: &str,
        token_hash: &str,
        created_at: &str,
        expires_at: &str,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO sessions (id, user_id, token_hash, created_at, expires_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, user_id, token_hash, created_at, expires_at],
        )?;
        Ok(())
    }

    /// Resolves an active, non-expired, non-revoked session by `token_hash`.
    pub fn find_active_session(
        &self,
        token_hash: &str,
        now_rfc3339: &str,
    ) -> Result<Option<SessionRecord>, StoreError> {
        self.conn
            .query_row(
                "SELECT id, user_id, expires_at FROM sessions
                 WHERE token_hash = ?1 AND revoked_at IS NULL AND expires_at > ?2",
                params![token_hash, now_rfc3339],
                |r| {
                    Ok(SessionRecord {
                        id: r.get(0)?,
                        user_id: r.get(1)?,
                        expires_at: r.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(StoreError::from)
    }

    /// Revokes a session by `id`.
    pub fn revoke_session(&self, id: &str, revoked_at: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE sessions SET revoked_at = ?2 WHERE id = ?1 AND revoked_at IS NULL",
            params![id, revoked_at],
        )?;
        Ok(())
    }

    /// Assigns or updates a user's `role` for `company_id`.
    pub fn assign_user_company(
        &self,
        user_id: &str,
        company_id: &str,
        role: &str,
        assigned_at: &str,
        assigned_by: &str,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO user_company_assignments (user_id, company_id, role, assigned_at, assigned_by)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(user_id, company_id) DO UPDATE SET role = excluded.role, assigned_at = excluded.assigned_at, assigned_by = excluded.assigned_by",
            params![user_id, company_id, role, assigned_at, assigned_by],
        )?;
        Ok(())
    }

    /// Returns the assigned role for `(user_id, company_id)`, or `None` if unassigned.
    pub fn get_user_company_role(
        &self,
        user_id: &str,
        company_id: &str,
    ) -> Result<Option<String>, StoreError> {
        self.conn
            .query_row(
                "SELECT role FROM user_company_assignments WHERE user_id = ?1 AND company_id = ?2",
                params![user_id, company_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(StoreError::from)
    }

    /// Returns `true` if `user_id` is an active `SystemAdmin`.
    pub fn is_active_system_admin(&self, user_id: &str) -> Result<bool, StoreError> {
        self.conn
            .query_row(
                "SELECT is_system_admin FROM users WHERE id = ?1 AND is_active = 1",
                params![user_id],
                |r| Ok(r.get::<_, i64>(0)? == 1),
            )
            .map_err(StoreError::from)
    }

    /// Returns a reference to the underlying connection.
    #[must_use]
    pub const fn connection(&self) -> &Connection {
        &self.conn
    }
}
