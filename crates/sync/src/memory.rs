//! In-memory [`OutboxStore`] and [`SyncInboxUnitOfWork`] implementation for unit and
//! integration testing (`SPEC-SYNC-001`).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use domain::gl::VoucherStatus;
use domain::{CompanyId, UserId};
use uuid::Uuid;

use crate::model::{CommandOutcome, OutboxCommand, SyncCheckpoint, SyncCommandState, SyncError};
use crate::ports::{OutboxStore, SyncInboxTx, SyncInboxUnitOfWork, SyncedDraftRecord};

/// Recorded audit log entry inside [`InMemorySyncStore`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InMemoryAuditRecord {
    /// Tenant company UUID.
    pub company_id: Option<CompanyId>,
    /// Server-verified actor UUID.
    pub actor: UserId,
    /// Audit action name (e.g., `"SYNC_ACCEPT_DRAFT"`).
    pub action: String,
    /// Target entity type.
    pub entity_type: String,
    /// Target entity ID.
    pub entity_id: String,
    /// JSON details payload.
    pub details: String,
    /// Server-assigned RFC-3339 timestamp.
    pub created_at: String,
}

/// Persisted draft/voucher entry inside [`InMemorySyncStore`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InMemoryDraft {
    /// Stored draft payload and server metadata.
    pub record: SyncedDraftRecord,
    /// Current lifecycle status (`Draft`, `Posted`, `Voided`).
    pub status: VoucherStatus,
    /// Official voucher number (`None` for synced drafts).
    pub voucher_number: Option<String>,
    /// Optimistic concurrency version.
    pub version: i64,
}

#[derive(Debug, Clone, Default)]
struct InMemoryState {
    restore_epochs: HashMap<CompanyId, i64>,
    outbox_order: Vec<Uuid>,
    outbox_commands: HashMap<Uuid, OutboxCommand>,
    checkpoints: HashMap<(CompanyId, String), SyncCheckpoint>,
    inbox_outcomes: HashMap<(CompanyId, Uuid), (i64, CommandOutcome)>,
    server_seqs: HashMap<CompanyId, i64>,
    accounts: HashMap<CompanyId, HashSet<String>>,
    closed_periods: HashSet<(CompanyId, i32, u8)>,
    drafts: HashMap<(CompanyId, Uuid), InMemoryDraft>,
    audits: Vec<InMemoryAuditRecord>,
}

/// Thread-safe in-memory store implementing both [`OutboxStore`] and [`SyncInboxUnitOfWork`]
/// with atomic transaction rollback and `restore_epoch` control for tests.
#[derive(Debug, Clone, Default)]
pub struct InMemorySyncStore {
    inner: Arc<Mutex<InMemoryState>>,
}

impl InMemorySyncStore {
    /// Creates an empty [`InMemorySyncStore`] with default `restore_epoch = 1`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Seeds valid Chart of Accounts codes for `company_id`.
    pub fn seed_company_accounts(&self, company_id: CompanyId, codes: &[&str]) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = guard.accounts.entry(company_id).or_default();
        for code in codes {
            entry.insert((*code).to_owned());
        }
    }

    /// Marks accounting period `(year, month)` for `company_id` as open or closed.
    pub fn set_period_closed(&self, company_id: CompanyId, year: i32, month: u8, closed: bool) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if closed {
            guard.closed_periods.insert((company_id, year, month));
        } else {
            guard.closed_periods.remove(&(company_id, year, month));
        }
    }

    /// Updates a voucher's central lifecycle status (e.g., simulating central `POST` or `VOID`).
    pub fn set_voucher_status(
        &self,
        company_id: CompanyId,
        entity_id: Uuid,
        status: VoucherStatus,
    ) {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(draft) = guard.drafts.get_mut(&(company_id, entity_id)) {
            draft.voucher_number = match &status {
                VoucherStatus::Draft => None,
                VoucherStatus::Posted { voucher_number }
                | VoucherStatus::Voided { voucher_number, .. } => Some(voucher_number.clone()),
            };
            draft.status = status;
        }
    }

    /// Increments `restore_epoch` for `company_id` (simulating a point-in-time DB restore)
    /// and returns the new epoch value.
    #[must_use]
    pub fn bump_restore_epoch(&self, company_id: CompanyId) -> i64 {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let current = *guard.restore_epochs.get(&company_id).unwrap_or(&1);
        let next = current + 1;
        guard.restore_epochs.insert(company_id, next);
        next
    }

    /// Reads the current `restore_epoch` for `company_id` (defaults to `1`).
    #[must_use]
    pub fn restore_epoch(&self, company_id: CompanyId) -> i64 {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        *guard.restore_epochs.get(&company_id).unwrap_or(&1)
    }

    /// Returns the number of stored drafts/vouchers for `company_id`.
    #[must_use]
    pub fn draft_count(&self, company_id: CompanyId) -> usize {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard
            .drafts
            .keys()
            .filter(|(cid, _)| *cid == company_id)
            .count()
    }

    /// Returns the number of recorded `sync_inbox` entries for `company_id`.
    #[must_use]
    pub fn inbox_count(&self, company_id: CompanyId) -> usize {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard
            .inbox_outcomes
            .keys()
            .filter(|(cid, _)| *cid == company_id)
            .count()
    }

    /// Returns all audit log entries recorded for `company_id`.
    #[must_use]
    pub fn audit_logs(&self, company_id: CompanyId) -> Vec<InMemoryAuditRecord> {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard
            .audits
            .iter()
            .filter(|entry| entry.company_id == Some(company_id))
            .cloned()
            .collect()
    }

    /// Returns a cloned snapshot of the stored draft for `(company_id, entity_id)`.
    #[must_use]
    pub fn get_draft(&self, company_id: CompanyId, entity_id: Uuid) -> Option<InMemoryDraft> {
        let guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        guard.drafts.get(&(company_id, entity_id)).cloned()
    }
}

impl OutboxStore for InMemorySyncStore {
    fn checkpoint(
        &self,
        company_id: CompanyId,
        device_id: &str,
    ) -> Result<SyncCheckpoint, SyncError> {
        let guard = self
            .inner
            .lock()
            .map_err(|e| SyncError::Storage(format!("lock poisoned: {e}")))?;
        Ok(guard
            .checkpoints
            .get(&(company_id, device_id.to_owned()))
            .cloned()
            .unwrap_or_else(|| SyncCheckpoint {
                company_id,
                device_id: device_id.to_owned(),
                known_epoch: 1,
                last_server_seq: 0,
            }))
    }

    fn save_checkpoint(&self, checkpoint: &SyncCheckpoint) -> Result<(), SyncError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|e| SyncError::Storage(format!("lock poisoned: {e}")))?;
        guard.checkpoints.insert(
            (checkpoint.company_id, checkpoint.device_id.clone()),
            checkpoint.clone(),
        );
        Ok(())
    }

    fn get_command(&self, command_uuid: Uuid) -> Result<Option<OutboxCommand>, SyncError> {
        let guard = self
            .inner
            .lock()
            .map_err(|e| SyncError::Storage(format!("lock poisoned: {e}")))?;
        Ok(guard.outbox_commands.get(&command_uuid).cloned())
    }

    fn save_command(&self, command: &OutboxCommand) -> Result<(), SyncError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|e| SyncError::Storage(format!("lock poisoned: {e}")))?;
        if !guard.outbox_commands.contains_key(&command.command_uuid) {
            guard.outbox_order.push(command.command_uuid);
        }
        guard
            .outbox_commands
            .insert(command.command_uuid, command.clone());
        Ok(())
    }

    fn list_commands_by_states(
        &self,
        company_id: CompanyId,
        device_id: &str,
        states: &[SyncCommandState],
        limit: usize,
    ) -> Result<Vec<OutboxCommand>, SyncError> {
        let guard = self
            .inner
            .lock()
            .map_err(|e| SyncError::Storage(format!("lock poisoned: {e}")))?;
        let mut out = Vec::new();
        for uuid in &guard.outbox_order {
            if out.len() >= limit {
                break;
            }
            if let Some(cmd) = guard.outbox_commands.get(uuid)
                && cmd.company_id == company_id
                && cmd.device_id == device_id
                && states.contains(&cmd.state)
            {
                out.push(cmd.clone());
            }
        }
        Ok(out)
    }
}

struct InMemoryInboxTx {
    state: InMemoryState,
}

impl SyncInboxTx for InMemoryInboxTx {
    fn read_restore_epoch(&self, company_id: CompanyId) -> Result<i64, SyncError> {
        Ok(*self.state.restore_epochs.get(&company_id).unwrap_or(&1))
    }

    fn current_server_seq(&self, company_id: CompanyId) -> Result<i64, SyncError> {
        Ok(*self.state.server_seqs.get(&company_id).unwrap_or(&0))
    }

    fn next_server_seq(&mut self, company_id: CompanyId) -> Result<i64, SyncError> {
        let next = self
            .state
            .server_seqs
            .get(&company_id)
            .copied()
            .unwrap_or(0)
            + 1;
        self.state.server_seqs.insert(company_id, next);
        Ok(next)
    }

    fn find_inbox_outcome(
        &self,
        company_id: CompanyId,
        command_uuid: Uuid,
    ) -> Result<Option<CommandOutcome>, SyncError> {
        Ok(self
            .state
            .inbox_outcomes
            .get(&(company_id, command_uuid))
            .map(|(_, outcome)| outcome.clone()))
    }

    fn record_inbox_outcome(
        &mut self,
        company_id: CompanyId,
        command_uuid: Uuid,
        _device_id: &str,
        _actor_id: UserId,
        _entity_id: Uuid,
        server_seq: i64,
        outcome: &CommandOutcome,
        _created_at: &str,
    ) -> Result<(), SyncError> {
        self.state
            .inbox_outcomes
            .insert((company_id, command_uuid), (server_seq, outcome.clone()));
        Ok(())
    }

    fn is_period_closed(
        &self,
        company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<bool, SyncError> {
        Ok(self
            .state
            .closed_periods
            .contains(&(company_id, year, month)))
    }

    fn account_exists(&self, company_id: CompanyId, account_code: &str) -> Result<bool, SyncError> {
        Ok(self
            .state
            .accounts
            .get(&company_id)
            .is_some_and(|codes| codes.contains(account_code)))
    }

    fn get_voucher_status(
        &self,
        company_id: CompanyId,
        entity_id: Uuid,
    ) -> Result<Option<VoucherStatus>, SyncError> {
        Ok(self
            .state
            .drafts
            .get(&(company_id, entity_id))
            .map(|draft| draft.status.clone()))
    }

    fn get_draft_version(
        &self,
        company_id: CompanyId,
        entity_id: Uuid,
    ) -> Result<Option<i64>, SyncError> {
        Ok(self
            .state
            .drafts
            .get(&(company_id, entity_id))
            .map(|draft| draft.version))
    }

    fn upsert_synced_draft(
        &mut self,
        draft: &SyncedDraftRecord,
        new_version: i64,
    ) -> Result<(), SyncError> {
        self.state.drafts.insert(
            (draft.company_id, draft.voucher_id.0),
            InMemoryDraft {
                record: draft.clone(),
                status: VoucherStatus::Draft,
                voucher_number: None,
                version: new_version,
            },
        );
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
        self.state.audits.push(InMemoryAuditRecord {
            company_id,
            actor,
            action: action.to_owned(),
            entity_type: entity_type.to_owned(),
            entity_id: entity_id.to_owned(),
            details: details.to_owned(),
            created_at: created_at.to_owned(),
        });
        Ok(())
    }
}

impl SyncInboxUnitOfWork for InMemorySyncStore {
    fn execute<T, F>(&self, _company_id: CompanyId, f: F) -> Result<T, SyncError>
    where
        F: FnOnce(&mut dyn SyncInboxTx) -> Result<T, SyncError> + Send + 'static,
        T: Send + 'static,
    {
        let mut guard = self
            .inner
            .lock()
            .map_err(|e| SyncError::Storage(format!("lock poisoned: {e}")))?;
        let mut tx = InMemoryInboxTx {
            state: guard.clone(),
        };
        let result = f(&mut tx)?;
        *guard = tx.state;
        Ok(result)
    }
}
