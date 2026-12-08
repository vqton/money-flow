//! Offline command sync crate: Outbox/Inbox, UUID idempotency, conflict detection, and `restore_epoch` (`SPEC-SYNC-001`).

pub mod inbox;
pub mod memory;
pub mod model;
pub mod outbox;
pub mod ports;

pub use inbox::InboxEngine;
pub use memory::{InMemoryAuditRecord, InMemoryDraft, InMemorySyncStore};
pub use model::{
    CommandOutcome, OutboxCommand, SyncBatchRequest, SyncBatchResponse, SyncCheckpoint,
    SyncCommandState, SyncConflict, SyncError, SyncPayload, SyncRejectionReason, SyncVoucherLine,
};
pub use outbox::OutboxEngine;
pub use ports::{OutboxStore, SyncInboxTx, SyncInboxUnitOfWork, SyncedDraftRecord};
