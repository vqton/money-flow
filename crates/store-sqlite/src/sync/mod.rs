//! SQLite adapters for `crates/sync` Outbox and Inbox persistence (`SPEC-SYNC-001`).

mod inbox;
mod outbox;

pub use inbox::SqliteSyncInboxUow;
pub use outbox::SqliteOutboxStore;

use sync::SyncError;

pub(super) fn sync_storage_err(err: impl std::fmt::Display) -> SyncError {
    SyncError::Storage(err.to_string())
}
