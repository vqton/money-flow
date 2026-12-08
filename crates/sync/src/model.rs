//! Offline command sync protocol models, errors, and state machine (`SPEC-SYNC-001`).

use std::fmt;
use std::str::FromStr;

use domain::{CompanyId, Money, UserId};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Errors raised by `crates/sync` outbox/inbox engines and persistence ports.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SyncError {
    /// Attempted an illegal [`SyncCommandState`] transition (`INV-SYNC-01`).
    #[error("invalid sync command state transition from {from} to {to}")]
    InvalidStateTransition {
        /// Current command state.
        from: SyncCommandState,
        /// Requested target state.
        to: SyncCommandState,
    },

    /// Malformed outbox command metadata or payload.
    #[error("invalid sync payload: {0}")]
    InvalidPayload(String),

    /// Referenced outbox command or sync entity was not found.
    #[error("sync entity not found: {0}")]
    NotFound(String),

    /// Persistence or serialization failure inside a sync store/adapter.
    #[error("sync storage error: {0}")]
    Storage(String),
}

/// Outbox command lifecycle state (`ADR-0009` §2.5, `INV-SYNC-01`).
///
/// Valid transitions:
/// - `LocalDraft -> PendingSync`
/// - `PendingSync -> Uploading`
/// - `Uploading -> { PendingSync | Rejected | Conflict | Accepted }`
/// - `Accepted -> PostedCentrally`
/// - `PostedCentrally -> Synchronized`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SyncCommandState {
    /// Saved locally on the workstation, not yet queued for upload.
    LocalDraft,
    /// Queued in the workstation outbox awaiting network upload.
    PendingSync,
    /// Currently in flight to the server inbox.
    Uploading,
    /// Rejected by server validation, authorization, tenant, or period-lock checks.
    Rejected,
    /// Rejected due to optimistic version conflict or centrally posted/voided voucher guard.
    Conflict,
    /// Accepted by server `InboxEngine` as an unposted central `DRAFT` voucher (`POC-06`).
    Accepted,
    /// Posted centrally by an authorized online approver (`ChiefAccountant` / SoD).
    PostedCentrally,
    /// Central posting confirmed back to the workstation checkpoint.
    Synchronized,
}

impl SyncCommandState {
    /// Returns the canonical uppercase string representation stored in SQLite.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LocalDraft => "LOCAL_DRAFT",
            Self::PendingSync => "PENDING_SYNC",
            Self::Uploading => "UPLOADING",
            Self::Rejected => "REJECTED",
            Self::Conflict => "CONFLICT",
            Self::Accepted => "ACCEPTED",
            Self::PostedCentrally => "POSTED_CENTRALLY",
            Self::Synchronized => "SYNCHRONIZED",
        }
    }

    /// Validates and performs a state transition according to `INV-SYNC-01`.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::InvalidStateTransition`] if transitioning from `self` to `next` is illegal.
    pub const fn transition_to(self, next: Self) -> Result<Self, SyncError> {
        let allowed = matches!(
            (self, next),
            (Self::LocalDraft, Self::PendingSync)
                | (Self::PendingSync, Self::Uploading)
                | (
                    Self::Uploading,
                    Self::PendingSync | Self::Rejected | Self::Conflict | Self::Accepted
                )
                | (Self::Accepted, Self::PostedCentrally)
                | (Self::PostedCentrally, Self::Synchronized)
        );
        if allowed {
            Ok(next)
        } else {
            Err(SyncError::InvalidStateTransition {
                from: self,
                to: next,
            })
        }
    }
}

impl fmt::Display for SyncCommandState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for SyncCommandState {
    type Err = SyncError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim() {
            "LOCAL_DRAFT" | "LocalDraft" => Ok(Self::LocalDraft),
            "PENDING_SYNC" | "PendingSync" => Ok(Self::PendingSync),
            "UPLOADING" | "Uploading" => Ok(Self::Uploading),
            "REJECTED" | "Rejected" => Ok(Self::Rejected),
            "CONFLICT" | "Conflict" => Ok(Self::Conflict),
            "ACCEPTED" | "Accepted" => Ok(Self::Accepted),
            "POSTED_CENTRALLY" | "PostedCentrally" => Ok(Self::PostedCentrally),
            "SYNCHRONIZED" | "Synchronized" => Ok(Self::Synchronized),
            other => Err(SyncError::InvalidPayload(format!(
                "unknown sync command state '{other}'"
            ))),
        }
    }
}

/// Single voucher line carried inside [`SyncPayload::UpsertVoucherDraft`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncVoucherLine {
    /// Chart of Accounts code (e.g., `"1111"`, `"5111"`).
    pub account_code: String,
    /// ISO 4217 currency code (e.g., `"VND"`, `"USD"`).
    pub currency_code: String,
    /// Original transaction-currency amount (`>= 0`).
    pub orig_amount: Money,
    /// Translation FX rate (`> 0`; `1` when `currency_code == "VND"`).
    pub fx_rate: Money,
    /// Functional currency (`VND`) debit amount.
    pub debit: Money,
    /// Functional currency (`VND`) credit amount.
    pub credit: Money,
    /// Optional department analytic dimension.
    pub dim_dept: Option<String>,
    /// Optional project analytic dimension.
    pub dim_project: Option<String>,
    /// Optional intra-company branch identifier.
    pub branch_id: Option<String>,
}

/// Command payload carried inside an [`OutboxCommand`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SyncPayload {
    /// Creates or updates an unposted central `DRAFT` voucher (`POC-06`).
    UpsertVoucherDraft {
        /// Voucher type code (e.g., `"PKT"`, `"PT"`, `"PC"`).
        voucher_type: String,
        /// Posting date in `YYYY-MM-DD` format.
        posting_date: String,
        /// Human-readable description.
        description: String,
        /// Intra-company elimination flag.
        intercompany: bool,
        /// Balanced double-entry voucher lines.
        lines: Vec<SyncVoucherLine>,
    },
}

/// Idempotent workstation outbox command (`ADR-0009` §2.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutboxCommand {
    /// Globally unique idempotency key for this command (`POC-05`).
    pub command_uuid: Uuid,
    /// Target tenant company UUID.
    pub company_id: CompanyId,
    /// Workstation/device identifier.
    pub device_id: String,
    /// Originating user identifier (verified against server session on ingestion).
    pub actor_id: UserId,
    /// Target aggregate type (e.g., `"voucher_draft"`).
    pub entity_type: String,
    /// Target draft voucher UUID.
    pub entity_id: Uuid,
    /// Optimistic version expected by the client (`0` for new draft, `>= 1` for updates).
    pub expected_version: i64,
    /// Workstation `restore_epoch` at the time the batch is prepared (`POC-12`).
    pub client_epoch: i64,
    /// Diagnostic client clock string; **never** trusted for `created_at` or `audit_logs` (`POC-17`).
    pub client_created_at_hint: String,
    /// Command payload.
    pub payload: SyncPayload,
    /// Current lifecycle state in the workstation outbox.
    pub state: SyncCommandState,
    /// Number of upload attempts started by the workstation.
    pub attempt_count: u32,
}

/// Workstation sync cursor and epoch fencing checkpoint per `(company_id, device_id)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncCheckpoint {
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Workstation/device identifier.
    pub device_id: String,
    /// Latest server `restore_epoch` known to this workstation (`1` initially).
    pub known_epoch: i64,
    /// Highest server inbox sequence number acknowledged by this workstation.
    pub last_server_seq: i64,
}

/// Batch upload request sent from workstation outbox to server inbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncBatchRequest {
    /// Target tenant company UUID.
    pub company_id: CompanyId,
    /// Sending workstation/device identifier.
    pub device_id: String,
    /// Workstation `restore_epoch` fence (`POC-12`).
    pub client_epoch: i64,
    /// Workstation's last acknowledged `server_seq`.
    pub last_server_seq: i64,
    /// Ordered batch of outbox commands.
    pub commands: Vec<OutboxCommand>,
}

/// Reason a command was permanently rejected by the server inbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SyncRejectionReason {
    /// Target posting period is closed (`POC-13`).
    PeriodClosed {
        /// Closed period label (`YYYY-MM`).
        period: String,
    },
    /// Command failed date, FX, double-entry, or COA validation.
    ValidationFailed {
        /// Human-readable validation error message.
        message: String,
    },
    /// Command actor does not match authenticated server session (`ADR-0003`).
    Forbidden {
        /// Human-readable authorization error message.
        message: String,
    },
    /// Command `company_id` does not match the batch/database `company_id` (`POC-03`).
    TenantMismatch,
}

/// Optimistic concurrency or central lifecycle conflict details (`POC-07`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncConflict {
    /// Conflicting draft/voucher entity UUID.
    pub entity_id: Uuid,
    /// Version expected by the offline command.
    pub expected_version: i64,
    /// Current version on the server (or current draft version when centrally `POSTED`/`VOIDED`).
    pub actual_version: i64,
}

/// Per-command ingestion outcome recorded in `sync_inbox` and returned to the workstation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum CommandOutcome {
    /// Draft accepted into central GL as unposted `DRAFT` (`POC-06`).
    Accepted {
        /// Processed command UUID.
        command_uuid: Uuid,
        /// Target draft voucher UUID.
        entity_id: Uuid,
        /// Server-assigned optimistic version after applying the draft.
        server_version: i64,
        /// Server-assigned monotonic inbox sequence number.
        server_seq: i64,
        /// Server-assigned RFC-3339 timestamp (`Clock`).
        accepted_at: String,
    },
    /// Command rejected due to validation, period lock, auth, or tenant mismatch.
    Rejected {
        /// Processed command UUID.
        command_uuid: Uuid,
        /// Structured rejection reason.
        reason: SyncRejectionReason,
    },
    /// Command rejected due to version conflict or central `POSTED`/`VOIDED` guard (`POC-07`).
    Conflict {
        /// Processed command UUID.
        command_uuid: Uuid,
        /// Structured conflict details.
        conflict: SyncConflict,
    },
}

impl CommandOutcome {
    /// Returns the `command_uuid` associated with this outcome.
    #[must_use]
    pub const fn command_uuid(&self) -> Uuid {
        match self {
            Self::Accepted { command_uuid, .. }
            | Self::Rejected { command_uuid, .. }
            | Self::Conflict { command_uuid, .. } => *command_uuid,
        }
    }
}

/// Server response returned by [`crate::InboxEngine::process_batch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SyncBatchResponse {
    /// Epoch mismatch detected (`req.client_epoch != server_epoch`); zero writes occurred (`POC-12`).
    ResyncRequired {
        /// Target tenant company UUID.
        company_id: CompanyId,
        /// Stale epoch supplied by the workstation.
        client_epoch: i64,
        /// Authoritative epoch currently persisted on the server.
        server_epoch: i64,
        /// Human-readable resync diagnostic reason.
        reason: String,
    },
    /// Batch processed under matching epoch; per-command outcomes returned.
    Applied {
        /// Target tenant company UUID.
        company_id: CompanyId,
        /// Authoritative server epoch.
        server_epoch: i64,
        /// Highest server inbox sequence number after processing this batch.
        new_server_seq: i64,
        /// Ordered outcomes matching each command in the request.
        outcomes: Vec<CommandOutcome>,
    },
}
