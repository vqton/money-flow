//! Outbox and Inbox persistence ports for `crates/sync` (`SPEC-SYNC-001`).

use app::gl::ports::StoredVoucherLine;
use domain::gl::VoucherStatus;
use domain::{CompanyId, UserId, VoucherId};
use uuid::Uuid;

use crate::model::{CommandOutcome, OutboxCommand, SyncCheckpoint, SyncCommandState, SyncError};

/// Normalized `DRAFT` voucher aggregate passed from [`crate::InboxEngine`] to [`SyncInboxTx`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncedDraftRecord {
    /// Target voucher UUID (`entity_id`).
    pub voucher_id: VoucherId,
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Normalized uppercase voucher type code (e.g., `"PKT"`).
    pub voucher_type: String,
    /// Period calendar year derived from `posting_date`.
    pub period_year: i32,
    /// Period calendar month (`1..=12`) derived from `posting_date`.
    pub period_month: u8,
    /// Validated posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Voucher description.
    pub description: String,
    /// Intra-company elimination flag.
    pub intercompany: bool,
    /// Server-verified creator/editor (`session_actor`).
    pub maker_id: UserId,
    /// Server-assigned UTC RFC-3339 timestamp (`Clock`).
    pub created_at: String,
    /// Validated double-entry voucher lines ordered by `line_no`.
    pub lines: Vec<StoredVoucherLine>,
}

/// Workstation-local outbox and checkpoint persistence port.
pub trait OutboxStore: Send + Sync {
    /// Loads the checkpoint for `(company_id, device_id)`, returning the default epoch `1` / seq `0`
    /// checkpoint if none has been saved yet.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn checkpoint(
        &self,
        company_id: CompanyId,
        device_id: &str,
    ) -> Result<SyncCheckpoint, SyncError>;

    /// Persists the updated workstation [`SyncCheckpoint`].
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn save_checkpoint(&self, checkpoint: &SyncCheckpoint) -> Result<(), SyncError>;

    /// Loads an [`OutboxCommand`] by its idempotency `command_uuid`.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn get_command(&self, command_uuid: Uuid) -> Result<Option<OutboxCommand>, SyncError>;

    /// Inserts or updates an [`OutboxCommand`] keyed by `command_uuid`.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn save_command(&self, command: &OutboxCommand) -> Result<(), SyncError>;

    /// Lists up to `limit` commands for `(company_id, device_id)` matching any state in `states`
    /// in deterministic queue order.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn list_commands_by_states(
        &self,
        company_id: CompanyId,
        device_id: &str,
        states: &[SyncCommandState],
        limit: usize,
    ) -> Result<Vec<OutboxCommand>, SyncError>;
}

/// Server-side transaction-scoped inbox and draft-ingestion port.
///
/// Intentionally non-`Send` so `rusqlite::Transaction` wrappers can implement it directly inside
/// `WriterActor::write_immediate` (`BEGIN IMMEDIATE`).
pub trait SyncInboxTx {
    /// Reads the authoritative `schema_metadata.restore_epoch` for `company_id`.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn read_restore_epoch(&self, company_id: CompanyId) -> Result<i64, SyncError>;

    /// Reads the current highest `server_seq` recorded in `sync_inbox` for `company_id` (`0` if empty).
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn current_server_seq(&self, company_id: CompanyId) -> Result<i64, SyncError>;

    /// Allocates the next monotonic `server_seq` for `company_id` inside this transaction.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn next_server_seq(&mut self, company_id: CompanyId) -> Result<i64, SyncError>;

    /// Looks up a previously recorded [`CommandOutcome`] by `(company_id, command_uuid)` (`POC-05`).
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn find_inbox_outcome(
        &self,
        company_id: CompanyId,
        command_uuid: Uuid,
    ) -> Result<Option<CommandOutcome>, SyncError>;

    /// Records a [`CommandOutcome`] in `sync_inbox` with monotonic `server_seq` and server `created_at`.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    #[allow(clippy::too_many_arguments)]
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
    ) -> Result<(), SyncError>;

    /// Returns `true` if the accounting period `(year, month)` for `company_id` is closed (`POC-13`).
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn is_period_closed(
        &self,
        company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<bool, SyncError>;

    /// Returns `true` if `account_code` exists in `company_id`'s Chart of Accounts.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn account_exists(&self, company_id: CompanyId, account_code: &str) -> Result<bool, SyncError>;

    /// Loads the current GL voucher status for `(company_id, entity_id)`, if any row exists.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn get_voucher_status(
        &self,
        company_id: CompanyId,
        entity_id: Uuid,
    ) -> Result<Option<VoucherStatus>, SyncError>;

    /// Loads the current optimistic draft version from `sync_draft_versions` for `(company_id, entity_id)`.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn get_draft_version(
        &self,
        company_id: CompanyId,
        entity_id: Uuid,
    ) -> Result<Option<i64>, SyncError>;

    /// Inserts or updates a `DRAFT` voucher (`status = 'DRAFT'`, `voucher_number = NULL`),
    /// replaces its `voucher_lines`, and sets `sync_draft_versions.version = new_version`.
    ///
    /// Must **never** transition a voucher to `POSTED` or allocate a `voucher_number` (`POC-06`).
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    fn upsert_synced_draft(
        &mut self,
        draft: &SyncedDraftRecord,
        new_version: i64,
    ) -> Result<(), SyncError>;

    /// Appends an immutable `audit_logs` record inside the same atomic write transaction.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure.
    #[allow(clippy::too_many_arguments)]
    fn record_audit(
        &mut self,
        company_id: Option<CompanyId>,
        actor: UserId,
        action: &str,
        entity_type: &str,
        entity_id: &str,
        details: &str,
        created_at: &str,
    ) -> Result<(), SyncError>;
}

/// Unit-of-Work port executing an entire [`crate::InboxEngine::process_batch`] inside one atomic
/// per-tenant write transaction (`BEGIN IMMEDIATE` in SQLite).
pub trait SyncInboxUnitOfWork: Send + Sync {
    /// Executes `f` atomically for `company_id`, rolling back all changes if `f` returns `Err`.
    ///
    /// # Errors
    ///
    /// Propagates any [`SyncError`] returned by the transaction manager or by `f`.
    fn execute<T, F>(&self, company_id: CompanyId, f: F) -> Result<T, SyncError>
    where
        F: FnOnce(&mut dyn SyncInboxTx) -> Result<T, SyncError> + Send + 'static,
        T: Send + 'static;
}
