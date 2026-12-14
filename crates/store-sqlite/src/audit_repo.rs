//! SQLite repository for reading `audit_logs`.

use std::sync::Arc;

use rusqlite::params;

use crate::StoreError;
use crate::pool::ClientPool;

/// Audit log entry DTO.
#[derive(Debug, Clone)]
pub struct AuditLogEntryDto {
    /// Timestamp (`RFC3339`).
    pub ts: String,
    /// Actor username / ID.
    pub actor: String,
    /// Action name.
    pub action: String,
    /// Target entity ID.
    pub target: String,
}

/// SQLite-backed repository for `audit_logs`.
pub struct SqliteAuditRepo {
    pool: Arc<ClientPool>,
}

impl SqliteAuditRepo {
    /// Creates a new [`SqliteAuditRepo`].
    #[must_use]
    pub fn new(pool: Arc<ClientPool>) -> Self {
        Self { pool }
    }

    /// Lists recent audit logs for `company_id`, optionally filtered by `query`.
    pub fn list_logs(
        &self,
        company_id: &str,
        query: Option<&str>,
        limit: usize,
    ) -> Result<Vec<AuditLogEntryDto>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let lim = limit.clamp(1, 500) as i64;
        let q = query.unwrap_or("").trim();
        if q.is_empty() {
            let mut stmt = conn.prepare(
                "SELECT created_at, actor, action, entity_id
                 FROM audit_logs
                 WHERE company_id = ?1
                 ORDER BY id DESC
                 LIMIT ?2",
            )?;
            let rows = stmt
                .query_map(params![company_id, lim], |r| {
                    Ok(AuditLogEntryDto {
                        ts: r.get(0)?,
                        actor: r.get(1)?,
                        action: r.get(2)?,
                        target: r.get(3)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(rows);
        }

        let pattern = format!("%{q}%");
        let mut stmt = conn.prepare(
            "SELECT created_at, actor, action, entity_id
             FROM audit_logs
             WHERE company_id = ?1
               AND (actor LIKE ?2 OR action LIKE ?2 OR entity_id LIKE ?2)
             ORDER BY id DESC
             LIMIT ?3",
        )?;
        let rows = stmt
            .query_map(params![company_id, pattern, lim], |r| {
                Ok(AuditLogEntryDto {
                    ts: r.get(0)?,
                    actor: r.get(1)?,
                    action: r.get(2)?,
                    target: r.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}
