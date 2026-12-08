//! Workstation-side outbox engine managing command queuing, retries, and epoch resets (`SPEC-SYNC-001`).

use domain::CompanyId;
use uuid::Uuid;

use crate::model::{
    CommandOutcome, OutboxCommand, SyncBatchRequest, SyncBatchResponse, SyncCheckpoint,
    SyncCommandState, SyncError,
};
use crate::ports::OutboxStore;

/// Workstation outbox state-machine engine backed by an [`OutboxStore`].
pub struct OutboxEngine<S: OutboxStore> {
    store: S,
}

impl<S: OutboxStore> OutboxEngine<S> {
    /// Constructs an [`OutboxEngine`] wrapping `store`.
    #[must_use]
    pub const fn new(store: S) -> Self {
        Self { store }
    }

    /// Returns a shared reference to the underlying [`OutboxStore`].
    #[must_use]
    pub const fn store(&self) -> &S {
        &self.store
    }

    /// Loads the current [`SyncCheckpoint`] for `(company_id, device_id)`.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] if loading the checkpoint fails.
    pub fn checkpoint(
        &self,
        company_id: CompanyId,
        device_id: &str,
    ) -> Result<SyncCheckpoint, SyncError> {
        self.store.checkpoint(company_id, device_id)
    }

    /// Saves a new [`SyncCommandState::LocalDraft`] command in the workstation outbox.
    ///
    /// Idempotent when called repeatedly with an identical `command_uuid`, `entity_id`, and
    /// `payload`. Rejects conflicting payloads reusing the same `command_uuid`.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::InvalidPayload`] if required metadata is blank, `expected_version < 0`,
    /// `state` is not [`SyncCommandState::LocalDraft`], or a conflicting command already exists for
    /// `command_uuid`, or [`SyncError::Storage`] on persistence failure.
    pub fn enqueue_draft(&self, mut cmd: OutboxCommand) -> Result<OutboxCommand, SyncError> {
        if cmd.device_id.trim().is_empty() {
            return Err(SyncError::InvalidPayload(
                "device_id must not be empty".to_owned(),
            ));
        }
        if cmd.entity_type.trim().is_empty() {
            return Err(SyncError::InvalidPayload(
                "entity_type must not be empty".to_owned(),
            ));
        }
        if cmd.expected_version < 0 {
            return Err(SyncError::InvalidPayload(
                "expected_version must be >= 0".to_owned(),
            ));
        }
        if cmd.state != SyncCommandState::LocalDraft {
            return Err(SyncError::InvalidPayload(format!(
                "enqueued command must start in LOCAL_DRAFT, got {}",
                cmd.state
            )));
        }

        if let Some(existing) = self.store.get_command(cmd.command_uuid)? {
            if existing.company_id == cmd.company_id
                && existing.entity_id == cmd.entity_id
                && existing.payload == cmd.payload
            {
                return Ok(existing);
            }
            return Err(SyncError::InvalidPayload(format!(
                "duplicate command_uuid {} with conflicting payload",
                cmd.command_uuid
            )));
        }

        if cmd.client_epoch <= 0 {
            cmd.client_epoch = self
                .store
                .checkpoint(cmd.company_id, &cmd.device_id)?
                .known_epoch;
        }

        self.store.save_command(&cmd)?;
        Ok(cmd)
    }

    /// Transitions a [`SyncCommandState::LocalDraft`] command to [`SyncCommandState::PendingSync`]
    /// and binds it to the current workstation `known_epoch`.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::NotFound`] if `command_uuid` does not exist,
    /// [`SyncError::InvalidStateTransition`] if the command is not in `LocalDraft`, or
    /// [`SyncError::Storage`] on persistence failure.
    pub fn mark_pending(&self, command_uuid: Uuid) -> Result<OutboxCommand, SyncError> {
        let mut cmd = self
            .store
            .get_command(command_uuid)?
            .ok_or_else(|| SyncError::NotFound(format!("outbox command {command_uuid}")))?;
        let next = cmd.state.transition_to(SyncCommandState::PendingSync)?;
        let cp = self.store.checkpoint(cmd.company_id, &cmd.device_id)?;
        cmd.state = next;
        cmd.client_epoch = cp.known_epoch;
        self.store.save_command(&cmd)?;
        Ok(cmd)
    }

    /// Claims up to `limit` [`SyncCommandState::PendingSync`] commands for `(company_id, device_id)`,
    /// transitioning them to [`SyncCommandState::Uploading`] and returning a [`SyncBatchRequest`].
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::InvalidPayload`] if `device_id` is empty, or [`SyncError`] on
    /// transition/storage failure.
    pub fn take_pending_batch(
        &self,
        company_id: CompanyId,
        device_id: &str,
        limit: usize,
    ) -> Result<SyncBatchRequest, SyncError> {
        self.take_batch_for_states(
            company_id,
            device_id,
            &[SyncCommandState::PendingSync],
            limit,
        )
    }

    /// Claims up to `limit` in-flight [`SyncCommandState::Uploading`] or queued
    /// [`SyncCommandState::PendingSync`] commands for idempotent retry using the exact same
    /// `command_uuid`s (`POC-05`).
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::InvalidPayload`] if `device_id` is empty, or [`SyncError`] on
    /// transition/storage failure.
    pub fn take_inflight_or_pending(
        &self,
        company_id: CompanyId,
        device_id: &str,
        limit: usize,
    ) -> Result<SyncBatchRequest, SyncError> {
        self.take_batch_for_states(
            company_id,
            device_id,
            &[SyncCommandState::Uploading, SyncCommandState::PendingSync],
            limit,
        )
    }

    /// Applies a [`SyncBatchResponse`] returned by the server inbox to the local outbox and
    /// checkpoint (`POC-12` epoch reset on `ResyncRequired`).
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::InvalidPayload`] if `device_id` is empty,
    /// [`SyncError::InvalidStateTransition`] if an outcome cannot be applied from the command's
    /// current state, or [`SyncError::Storage`] on persistence failure.
    pub fn apply_batch_response(
        &self,
        device_id: &str,
        response: &SyncBatchResponse,
    ) -> Result<(), SyncError> {
        if device_id.trim().is_empty() {
            return Err(SyncError::InvalidPayload(
                "device_id must not be empty".to_owned(),
            ));
        }

        match response {
            SyncBatchResponse::ResyncRequired {
                company_id,
                server_epoch,
                ..
            } => {
                let mut cp = self.store.checkpoint(*company_id, device_id)?;
                cp.known_epoch = *server_epoch;
                cp.last_server_seq = 0;
                self.store.save_checkpoint(&cp)?;

                let uploading = self.store.list_commands_by_states(
                    *company_id,
                    device_id,
                    &[SyncCommandState::Uploading],
                    usize::MAX,
                )?;
                for mut cmd in uploading {
                    cmd.state = cmd.state.transition_to(SyncCommandState::PendingSync)?;
                    cmd.client_epoch = *server_epoch;
                    self.store.save_command(&cmd)?;
                }

                let pending = self.store.list_commands_by_states(
                    *company_id,
                    device_id,
                    &[SyncCommandState::PendingSync],
                    usize::MAX,
                )?;
                for mut cmd in pending {
                    if cmd.client_epoch != *server_epoch {
                        cmd.client_epoch = *server_epoch;
                        self.store.save_command(&cmd)?;
                    }
                }
            }
            SyncBatchResponse::Applied {
                company_id,
                server_epoch,
                new_server_seq,
                outcomes,
            } => {
                let mut cp = self.store.checkpoint(*company_id, device_id)?;
                cp.known_epoch = *server_epoch;
                if *new_server_seq > cp.last_server_seq {
                    cp.last_server_seq = *new_server_seq;
                }
                self.store.save_checkpoint(&cp)?;

                for outcome in outcomes {
                    let Some(mut cmd) = self.store.get_command(outcome.command_uuid())? else {
                        continue;
                    };
                    let target = match outcome {
                        CommandOutcome::Accepted { .. } => SyncCommandState::Accepted,
                        CommandOutcome::Rejected { .. } => SyncCommandState::Rejected,
                        CommandOutcome::Conflict { .. } => SyncCommandState::Conflict,
                    };
                    if cmd.state != target {
                        cmd.state = cmd.state.transition_to(target)?;
                        self.store.save_command(&cmd)?;
                    }
                }
            }
        }

        Ok(())
    }

    /// Advances an [`SyncCommandState::Accepted`] command to [`SyncCommandState::PostedCentrally`]
    /// after central GL posting completes.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::NotFound`] if missing, [`SyncError::InvalidStateTransition`] if not in
    /// `Accepted`, or [`SyncError::Storage`] on persistence failure.
    pub fn mark_posted_centrally(&self, command_uuid: Uuid) -> Result<OutboxCommand, SyncError> {
        self.transition_command(command_uuid, SyncCommandState::PostedCentrally)
    }

    /// Advances a [`SyncCommandState::PostedCentrally`] command to
    /// [`SyncCommandState::Synchronized`] once the central posting checkpoint is confirmed.
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::NotFound`] if missing, [`SyncError::InvalidStateTransition`] if not in
    /// `PostedCentrally`, or [`SyncError::Storage`] on persistence failure.
    pub fn mark_synchronized(&self, command_uuid: Uuid) -> Result<OutboxCommand, SyncError> {
        self.transition_command(command_uuid, SyncCommandState::Synchronized)
    }

    fn transition_command(
        &self,
        command_uuid: Uuid,
        target: SyncCommandState,
    ) -> Result<OutboxCommand, SyncError> {
        let mut cmd = self
            .store
            .get_command(command_uuid)?
            .ok_or_else(|| SyncError::NotFound(format!("outbox command {command_uuid}")))?;
        cmd.state = cmd.state.transition_to(target)?;
        self.store.save_command(&cmd)?;
        Ok(cmd)
    }

    fn take_batch_for_states(
        &self,
        company_id: CompanyId,
        device_id: &str,
        states: &[SyncCommandState],
        limit: usize,
    ) -> Result<SyncBatchRequest, SyncError> {
        if device_id.trim().is_empty() {
            return Err(SyncError::InvalidPayload(
                "device_id must not be empty".to_owned(),
            ));
        }

        let cp = self.store.checkpoint(company_id, device_id)?;
        let queued = self
            .store
            .list_commands_by_states(company_id, device_id, states, limit)?;
        let mut commands = Vec::with_capacity(queued.len());

        for mut cmd in queued {
            if cmd.state == SyncCommandState::PendingSync {
                cmd.state = cmd.state.transition_to(SyncCommandState::Uploading)?;
                cmd.client_epoch = cp.known_epoch;
            }
            cmd.attempt_count = cmd.attempt_count.saturating_add(1);
            self.store.save_command(&cmd)?;
            commands.push(cmd);
        }

        Ok(SyncBatchRequest {
            company_id,
            device_id: device_id.to_owned(),
            client_epoch: cp.known_epoch,
            last_server_seq: cp.last_server_seq,
            commands,
        })
    }
}
