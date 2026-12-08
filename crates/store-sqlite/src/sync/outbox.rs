//! Workstation-local SQLite implementation of `sync::ports::OutboxStore` (`SPEC-SYNC-001`).

use std::path::Path;
use std::str::FromStr;
use std::sync::Mutex;

use domain::CompanyId;
use rusqlite::{Connection, OptionalExtension, params};
use sync::ports::OutboxStore;
use sync::{OutboxCommand, SyncCheckpoint, SyncCommandState, SyncError};
use uuid::Uuid;

use crate::StoreError;
use crate::connection::{SqliteConfig, open_connection};

use super::sync_storage_err;

/// Workstation-local durable SQLite store implementing [`OutboxStore`].
pub struct SqliteOutboxStore {
    conn: Mutex<Connection>,
}

impl SqliteOutboxStore {
    /// Opens or initializes a workstation-local SQLite outbox database at `path`.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::NetworkPathForbidden`] for UNC/network share paths or
    /// [`StoreError::Sqlite`] if opening or schema initialization fails.
    pub fn open(path: &Path, cfg: &SqliteConfig) -> Result<Self, StoreError> {
        let raw = path.to_string_lossy();
        if raw.starts_with(r"\\") || raw.starts_with("//") {
            return Err(StoreError::NetworkPathForbidden);
        }
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent).map_err(|e| {
                StoreError::Sqlite(rusqlite::Error::InvalidPath(e.to_string().into()))
            })?;
        }

        let conn = open_connection(path, cfg)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS sync_outbox (
                command_uuid TEXT PRIMARY KEY NOT NULL,
                company_id TEXT NOT NULL,
                device_id TEXT NOT NULL,
                state TEXT NOT NULL,
                client_epoch INTEGER NOT NULL,
                attempt_count INTEGER NOT NULL DEFAULT 0,
                payload_json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS sync_checkpoints (
                company_id TEXT NOT NULL,
                device_id TEXT NOT NULL,
                known_epoch INTEGER NOT NULL DEFAULT 1,
                last_server_seq INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (company_id, device_id)
            );",
        )?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }
}

impl OutboxStore for SqliteOutboxStore {
    fn checkpoint(
        &self,
        company_id: CompanyId,
        device_id: &str,
    ) -> Result<SyncCheckpoint, SyncError> {
        let guard = self
            .conn
            .lock()
            .map_err(|_| SyncError::Storage("outbox connection lock poisoned".to_owned()))?;
        let row: Option<(i64, i64)> = guard
            .query_row(
                "SELECT known_epoch, last_server_seq FROM sync_checkpoints
                 WHERE company_id = ?1 AND device_id = ?2",
                params![company_id.0.to_string(), device_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(sync_storage_err)?;

        Ok(match row {
            Some((known_epoch, last_server_seq)) => SyncCheckpoint {
                company_id,
                device_id: device_id.to_owned(),
                known_epoch,
                last_server_seq,
            },
            None => SyncCheckpoint {
                company_id,
                device_id: device_id.to_owned(),
                known_epoch: 1,
                last_server_seq: 0,
            },
        })
    }

    fn save_checkpoint(&self, checkpoint: &SyncCheckpoint) -> Result<(), SyncError> {
        let guard = self
            .conn
            .lock()
            .map_err(|_| SyncError::Storage("outbox connection lock poisoned".to_owned()))?;
        guard
            .execute(
                "INSERT INTO sync_checkpoints (company_id, device_id, known_epoch, last_server_seq)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(company_id, device_id) DO UPDATE SET
                     known_epoch = excluded.known_epoch,
                     last_server_seq = excluded.last_server_seq",
                params![
                    checkpoint.company_id.0.to_string(),
                    checkpoint.device_id,
                    checkpoint.known_epoch,
                    checkpoint.last_server_seq,
                ],
            )
            .map_err(sync_storage_err)?;
        Ok(())
    }

    fn get_command(&self, command_uuid: Uuid) -> Result<Option<OutboxCommand>, SyncError> {
        let guard = self
            .conn
            .lock()
            .map_err(|_| SyncError::Storage("outbox connection lock poisoned".to_owned()))?;
        let raw: Option<String> = guard
            .query_row(
                "SELECT payload_json FROM sync_outbox WHERE command_uuid = ?1",
                params![command_uuid.to_string()],
                |r| r.get(0),
            )
            .optional()
            .map_err(sync_storage_err)?;

        raw.map(|json| serde_json::from_str(&json).map_err(sync_storage_err))
            .transpose()
    }

    fn save_command(&self, command: &OutboxCommand) -> Result<(), SyncError> {
        let guard = self
            .conn
            .lock()
            .map_err(|_| SyncError::Storage("outbox connection lock poisoned".to_owned()))?;
        let payload_json = serde_json::to_string(command).map_err(sync_storage_err)?;
        guard
            .execute(
                "INSERT INTO sync_outbox (
                     command_uuid, company_id, device_id, state,
                     client_epoch, attempt_count, payload_json, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(command_uuid) DO UPDATE SET
                     company_id = excluded.company_id,
                     device_id = excluded.device_id,
                     state = excluded.state,
                     client_epoch = excluded.client_epoch,
                     attempt_count = excluded.attempt_count,
                     payload_json = excluded.payload_json,
                     updated_at = excluded.updated_at",
                params![
                    command.command_uuid.to_string(),
                    command.company_id.0.to_string(),
                    command.device_id,
                    command.state.as_str(),
                    command.client_epoch,
                    i64::from(command.attempt_count),
                    payload_json,
                    command.client_created_at_hint,
                ],
            )
            .map_err(sync_storage_err)?;
        Ok(())
    }

    fn list_commands_by_states(
        &self,
        company_id: CompanyId,
        device_id: &str,
        states: &[SyncCommandState],
        limit: usize,
    ) -> Result<Vec<OutboxCommand>, SyncError> {
        if states.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }

        let guard = self
            .conn
            .lock()
            .map_err(|_| SyncError::Storage("outbox connection lock poisoned".to_owned()))?;
        let mut stmt = guard
            .prepare(
                "SELECT state, payload_json FROM sync_outbox
                 WHERE company_id = ?1 AND device_id = ?2
                 ORDER BY rowid ASC",
            )
            .map_err(sync_storage_err)?;

        let rows = stmt
            .query_map(params![company_id.0.to_string(), device_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })
            .map_err(sync_storage_err)?;

        let mut out = Vec::new();
        for row in rows {
            if out.len() >= limit {
                break;
            }
            let (state_str, payload_json) = row.map_err(sync_storage_err)?;
            let state = SyncCommandState::from_str(&state_str)?;
            if states.contains(&state) {
                let cmd: OutboxCommand =
                    serde_json::from_str(&payload_json).map_err(sync_storage_err)?;
                out.push(cmd);
            }
        }
        Ok(out)
    }
}
