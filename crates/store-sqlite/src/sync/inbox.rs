//! SQLite implementation of `sync::ports::{SyncInboxUnitOfWork, SyncInboxTx}` (`SPEC-SYNC-001`).

use std::sync::{Arc, Mutex};

use domain::gl::VoucherStatus;
use domain::{CompanyId, UserId};
use rusqlite::{OptionalExtension, Transaction, params};
use sync::ports::{SyncInboxTx, SyncInboxUnitOfWork, SyncedDraftRecord};
use sync::{CommandOutcome, SyncError};
use uuid::Uuid;

use crate::StoreError;
use crate::audit::append_audit_in_tx;
use crate::pool::ClientPool;

use super::sync_storage_err;

/// SQLite-backed [`SyncInboxUnitOfWork`] executing each sync batch inside `BEGIN IMMEDIATE`.
pub struct SqliteSyncInboxUow {
    pool: Arc<ClientPool>,
}

impl SqliteSyncInboxUow {
    /// Creates a [`SqliteSyncInboxUow`] backed by `pool`.
    #[must_use]
    pub fn new(pool: Arc<ClientPool>) -> Self {
        Self { pool }
    }
}

impl SyncInboxUnitOfWork for SqliteSyncInboxUow {
    fn execute<T, F>(&self, company_id: CompanyId, f: F) -> Result<T, SyncError>
    where
        F: FnOnce(&mut dyn SyncInboxTx) -> Result<T, SyncError> + Send + 'static,
        T: Send + 'static,
    {
        let writer = self
            .pool
            .writer(&company_id.0.to_string())
            .map_err(sync_storage_err)?;
        let captured: Arc<Mutex<Option<SyncError>>> = Arc::new(Mutex::new(None));
        let captured_tx = Arc::clone(&captured);

        let res = writer.write_immediate(move |tx| {
            let mut sync_tx = SqliteSyncInboxTx {
                tx,
                max_seq_allocated: None,
            };
            match f(&mut sync_tx) {
                Ok(val) => Ok(val),
                Err(sync_err) => {
                    if let Ok(mut guard) = captured_tx.lock() {
                        *guard = Some(sync_err);
                    }
                    // Signal WriterActor to abort and drop the transaction without committing.
                    Err(StoreError::WriterClosed)
                }
            }
        });

        match res {
            Ok(val) => Ok(val),
            Err(store_err) => {
                if let Ok(mut guard) = captured.lock()
                    && let Some(sync_err) = guard.take()
                {
                    return Err(sync_err);
                }
                Err(SyncError::Storage(store_err.to_string()))
            }
        }
    }
}

struct SqliteSyncInboxTx<'a> {
    tx: &'a Transaction<'a>,
    max_seq_allocated: Option<i64>,
}

impl SyncInboxTx for SqliteSyncInboxTx<'_> {
    fn read_restore_epoch(&self, _company_id: CompanyId) -> Result<i64, SyncError> {
        self.tx
            .query_row(
                "SELECT restore_epoch FROM schema_metadata WHERE id = 1",
                [],
                |r| r.get(0),
            )
            .map_err(sync_storage_err)
    }

    fn current_server_seq(&self, company_id: CompanyId) -> Result<i64, SyncError> {
        let db_max: i64 = self
            .tx
            .query_row(
                "SELECT COALESCE(MAX(server_seq), 0) FROM sync_inbox WHERE company_id = ?1",
                params![company_id.0.to_string()],
                |r| r.get(0),
            )
            .map_err(sync_storage_err)?;
        Ok(self.max_seq_allocated.map_or(db_max, |m| db_max.max(m)))
    }

    fn next_server_seq(&mut self, company_id: CompanyId) -> Result<i64, SyncError> {
        let current = self.current_server_seq(company_id)?;
        let next = current
            .checked_add(1)
            .ok_or_else(|| SyncError::Storage("server_seq overflow".to_owned()))?;
        self.max_seq_allocated = Some(next);
        Ok(next)
    }

    fn find_inbox_outcome(
        &self,
        company_id: CompanyId,
        command_uuid: Uuid,
    ) -> Result<Option<CommandOutcome>, SyncError> {
        let raw: Option<String> = self
            .tx
            .query_row(
                "SELECT outcome_json FROM sync_inbox WHERE company_id = ?1 AND command_uuid = ?2",
                params![company_id.0.to_string(), command_uuid.to_string()],
                |r| r.get(0),
            )
            .optional()
            .map_err(sync_storage_err)?;

        raw.map(|json| serde_json::from_str(&json).map_err(sync_storage_err))
            .transpose()
    }

    fn record_inbox_outcome(
        &mut self,
        company_id: CompanyId,
        command_uuid: Uuid,
        device_id: &str,
        actor_id: UserId,
        entity_id: Uuid,
        server_seq: i64,
        outcome: &CommandOutcome,
        created_at: &str,
    ) -> Result<(), SyncError> {
        let outcome_kind = match outcome {
            CommandOutcome::Accepted { .. } => "ACCEPTED",
            CommandOutcome::Rejected { .. } => "REJECTED",
            CommandOutcome::Conflict { .. } => "CONFLICT",
        };
        let outcome_json = serde_json::to_string(outcome).map_err(sync_storage_err)?;

        self.tx
            .execute(
                "INSERT INTO sync_inbox (
                     command_uuid, company_id, device_id, actor_id, entity_id,
                     outcome_kind, outcome_json, server_seq, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    command_uuid.to_string(),
                    company_id.0.to_string(),
                    device_id,
                    actor_id.0.to_string(),
                    entity_id.to_string(),
                    outcome_kind,
                    outcome_json,
                    server_seq,
                    created_at,
                ],
            )
            .map_err(sync_storage_err)?;

        self.max_seq_allocated = Some(
            self.max_seq_allocated
                .map_or(server_seq, |m| m.max(server_seq)),
        );
        Ok(())
    }

    fn is_period_closed(
        &self,
        company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<bool, SyncError> {
        let closed: Option<i64> = self
            .tx
            .query_row(
                "SELECT is_closed FROM accounting_periods
                 WHERE company_id = ?1 AND year = ?2 AND month = ?3",
                params![company_id.0.to_string(), year, i64::from(month)],
                |r| r.get(0),
            )
            .optional()
            .map_err(sync_storage_err)?;
        Ok(closed == Some(1))
    }

    fn account_exists(&self, company_id: CompanyId, account_code: &str) -> Result<bool, SyncError> {
        let exists: Option<i64> = self
            .tx
            .query_row(
                "SELECT 1 FROM accounts WHERE company_id = ?1 AND code = ?2",
                params![company_id.0.to_string(), account_code],
                |r| r.get(0),
            )
            .optional()
            .map_err(sync_storage_err)?;
        Ok(exists.is_some())
    }

    fn get_voucher_status(
        &self,
        company_id: CompanyId,
        entity_id: Uuid,
    ) -> Result<Option<VoucherStatus>, SyncError> {
        let row: Option<(String, Option<String>, Option<String>)> = self
            .tx
            .query_row(
                "SELECT status, voucher_number, void_reason
                 FROM vouchers WHERE id = ?1 AND company_id = ?2",
                params![entity_id.to_string(), company_id.0.to_string()],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .map_err(sync_storage_err)?;

        let Some((status_str, voucher_number, void_reason)) = row else {
            return Ok(None);
        };

        match status_str.as_str() {
            "DRAFT" => Ok(Some(VoucherStatus::Draft)),
            "POSTED" => Ok(Some(VoucherStatus::Posted {
                voucher_number: voucher_number.unwrap_or_default(),
            })),
            "VOIDED" => Ok(Some(VoucherStatus::Voided {
                voucher_number: voucher_number.unwrap_or_default(),
                reason: void_reason.unwrap_or_default(),
            })),
            other => Err(SyncError::Storage(format!(
                "unknown voucher status '{other}'"
            ))),
        }
    }

    fn get_draft_version(
        &self,
        company_id: CompanyId,
        entity_id: Uuid,
    ) -> Result<Option<i64>, SyncError> {
        self.tx
            .query_row(
                "SELECT version FROM sync_draft_versions WHERE company_id = ?1 AND entity_id = ?2",
                params![company_id.0.to_string(), entity_id.to_string()],
                |r| r.get(0),
            )
            .optional()
            .map_err(sync_storage_err)
    }

    fn upsert_synced_draft(
        &mut self,
        draft: &SyncedDraftRecord,
        new_version: i64,
    ) -> Result<(), SyncError> {
        let vid = draft.voucher_id.0.to_string();
        let cid = draft.company_id.0.to_string();

        let rows = self
            .tx
            .execute(
                "INSERT INTO vouchers (
                     id, company_id, voucher_type, voucher_number, period_year, period_month,
                     posting_date, description, status, intercompany, maker_id, created_at
                 ) VALUES (?1, ?2, ?3, NULL, ?4, ?5, ?6, ?7, 'DRAFT', ?8, ?9, ?10)
                 ON CONFLICT(id) DO UPDATE SET
                     voucher_type = excluded.voucher_type,
                     voucher_number = NULL,
                     period_year = excluded.period_year,
                     period_month = excluded.period_month,
                     posting_date = excluded.posting_date,
                     description = excluded.description,
                     status = 'DRAFT',
                     intercompany = excluded.intercompany,
                     maker_id = excluded.maker_id,
                     created_at = excluded.created_at
                 WHERE vouchers.company_id = excluded.company_id
                   AND vouchers.status = 'DRAFT'",
                params![
                    vid,
                    cid,
                    draft.voucher_type,
                    draft.period_year,
                    i64::from(draft.period_month),
                    draft.posting_date,
                    draft.description,
                    i64::from(draft.intercompany),
                    draft.maker_id.0.to_string(),
                    draft.created_at,
                ],
            )
            .map_err(sync_storage_err)?;

        if rows == 0 {
            return Err(SyncError::Storage(format!(
                "cannot upsert synced draft {vid}: missing draft status or tenant mismatch"
            )));
        }

        // Permitted by 0006 trg_voucher_lines_no_delete while vouchers.status == 'DRAFT'.
        self.tx
            .execute(
                "DELETE FROM voucher_lines WHERE voucher_id = ?1 AND company_id = ?2",
                params![vid, cid],
            )
            .map_err(sync_storage_err)?;

        for line in &draft.lines {
            self.tx
                .execute(
                    "INSERT INTO voucher_lines (
                         voucher_id, company_id, line_no, account_code, currency_code,
                         orig_amount, fx_rate, debit, credit, dim_dept, dim_project, branch_id
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                    params![
                        vid,
                        cid,
                        i64::from(line.line_no),
                        line.account_code,
                        line.currency_code,
                        line.orig_amount.to_string(),
                        line.fx_rate.to_string(),
                        line.debit.to_string(),
                        line.credit.to_string(),
                        line.dim_dept,
                        line.dim_project,
                        line.branch_id,
                    ],
                )
                .map_err(sync_storage_err)?;
        }

        self.tx
            .execute(
                "INSERT INTO sync_draft_versions (company_id, entity_id, version)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(company_id, entity_id) DO UPDATE SET version = excluded.version",
                params![cid, vid, new_version],
            )
            .map_err(sync_storage_err)?;

        Ok(())
    }

    fn record_audit(
        &mut self,
        company_id: Option<CompanyId>,
        actor: UserId,
        action: &str,
        entity_type: &str,
        entity_id: &str,
        details: &str,
        created_at: &str,
    ) -> Result<(), SyncError> {
        let id = Uuid::new_v4().to_string();
        let cid = company_id.map(|c| c.0.to_string());
        let actor_str = actor.0.to_string();
        append_audit_in_tx(
            self.tx,
            &id,
            cid.as_deref(),
            &actor_str,
            action,
            entity_type,
            entity_id,
            details,
            created_at,
        )
        .map_err(sync_storage_err)
    }
}
