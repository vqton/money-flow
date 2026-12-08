//! Atomic append-only `audit_logs` writer (`SPEC-FND-003`).

use rusqlite::{Transaction, params};

use crate::StoreError;

/// Appends an immutable `audit_logs` row inside an active `BEGIN IMMEDIATE` transaction.
#[allow(clippy::too_many_arguments)]
pub fn append_audit_in_tx(
    tx: &Transaction<'_>,
    id: &str,
    company_id: Option<&str>,
    actor: &str,
    action: &str,
    entity_type: &str,
    entity_id: &str,
    details: &str,
    created_at: &str,
) -> Result<(), StoreError> {
    tx.execute(
        "INSERT INTO audit_logs (id, company_id, actor, action, entity_type, entity_id, details, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            id,
            company_id,
            actor,
            action,
            entity_type,
            entity_id,
            details,
            created_at
        ],
    )?;
    Ok(())
}
