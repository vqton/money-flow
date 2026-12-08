//! Server-side atomic inbox ingestion engine (`SPEC-SYNC-001`).

use std::collections::BTreeSet;

use app::gl::ports::StoredVoucherLine;
use app::gl::validation::{
    json_escape, normalize_voucher_type, parse_posting_date, validate_period_ym,
    validate_stored_lines,
};
use app::ports::Clock;
use domain::gl::VoucherStatus;
use domain::{CompanyId, Money, UserId, VoucherId};

use crate::model::{
    CommandOutcome, OutboxCommand, SyncBatchRequest, SyncBatchResponse, SyncConflict, SyncError,
    SyncPayload, SyncRejectionReason, SyncVoucherLine,
};
use crate::ports::{SyncInboxTx, SyncInboxUnitOfWork, SyncedDraftRecord};

/// Server-side inbox command processor enforcing epoch fencing, idempotency, period locks,
/// double-entry validation, optimistic version checks, and `DRAFT`-only ingestion.
pub struct InboxEngine;

impl InboxEngine {
    /// Processes a [`SyncBatchRequest`] atomically inside `uow` using server-derived `clock` and
    /// `session_actor` (`ADR-0003`, `SPEC-SYNC-001` §5).
    ///
    /// # Errors
    ///
    /// Returns [`SyncError::Storage`] on persistence failure or [`SyncError::InvalidPayload`] if
    /// batch metadata is malformed. Per-command business/validation failures are recorded in
    /// `sync_inbox` and returned as [`CommandOutcome::Rejected`] or [`CommandOutcome::Conflict`].
    pub fn process_batch<U: SyncInboxUnitOfWork>(
        uow: &U,
        clock: &dyn Clock,
        session_actor: UserId,
        req: SyncBatchRequest,
    ) -> Result<SyncBatchResponse, SyncError> {
        if req.device_id.trim().is_empty() {
            return Err(SyncError::InvalidPayload(
                "device_id must not be empty".to_owned(),
            ));
        }
        let server_now = clock.now_rfc3339();
        let company_id = req.company_id;

        uow.execute(company_id, move |tx| {
            let server_epoch = tx.read_restore_epoch(req.company_id)?;
            if req.client_epoch != server_epoch {
                return Ok(SyncBatchResponse::ResyncRequired {
                    company_id: req.company_id,
                    client_epoch: req.client_epoch,
                    server_epoch,
                    reason: format!(
                        "client epoch {} does not match server epoch {}",
                        req.client_epoch, server_epoch
                    ),
                });
            }

            let mut new_server_seq = tx.current_server_seq(req.company_id)?;
            let mut outcomes = Vec::with_capacity(req.commands.len());

            for cmd in &req.commands {
                let outcome = process_single_command(
                    tx,
                    req.company_id,
                    &req.device_id,
                    session_actor,
                    &server_now,
                    cmd,
                )?;
                let current_seq = tx.current_server_seq(req.company_id)?;
                new_server_seq = new_server_seq.max(current_seq);
                outcomes.push(outcome);
            }

            Ok(SyncBatchResponse::Applied {
                company_id: req.company_id,
                server_epoch,
                new_server_seq,
                outcomes,
            })
        })
    }
}

fn process_single_command(
    tx: &mut dyn SyncInboxTx,
    batch_company_id: CompanyId,
    batch_device_id: &str,
    session_actor: UserId,
    server_now: &str,
    cmd: &OutboxCommand,
) -> Result<CommandOutcome, SyncError> {
    if cmd.company_id != batch_company_id {
        if let Some(prev) = tx.find_inbox_outcome(batch_company_id, cmd.command_uuid)? {
            return Ok(prev);
        }
        return record_outcome_only(
            tx,
            batch_company_id,
            batch_device_id,
            session_actor,
            cmd,
            server_now,
            CommandOutcome::Rejected {
                command_uuid: cmd.command_uuid,
                reason: SyncRejectionReason::TenantMismatch,
            },
        );
    }

    if cmd.actor_id != session_actor {
        if let Some(prev) = tx.find_inbox_outcome(batch_company_id, cmd.command_uuid)? {
            return Ok(prev);
        }
        return record_outcome_only(
            tx,
            batch_company_id,
            batch_device_id,
            session_actor,
            cmd,
            server_now,
            CommandOutcome::Rejected {
                command_uuid: cmd.command_uuid,
                reason: SyncRejectionReason::Forbidden {
                    message: "command actor does not match authenticated session".to_owned(),
                },
            },
        );
    }

    if let Some(prev) = tx.find_inbox_outcome(batch_company_id, cmd.command_uuid)? {
        return Ok(prev);
    }

    let validated = match validate_command_payload(tx, batch_company_id, cmd) {
        Ok(v) => v,
        Err(message) => {
            return record_outcome_only(
                tx,
                batch_company_id,
                batch_device_id,
                session_actor,
                cmd,
                server_now,
                CommandOutcome::Rejected {
                    command_uuid: cmd.command_uuid,
                    reason: SyncRejectionReason::ValidationFailed { message },
                },
            );
        }
    };

    if tx.is_period_closed(
        batch_company_id,
        validated.period_year,
        validated.period_month,
    )? {
        let period = format!("{:04}-{:02}", validated.period_year, validated.period_month);
        return record_outcome_only(
            tx,
            batch_company_id,
            batch_device_id,
            session_actor,
            cmd,
            server_now,
            CommandOutcome::Rejected {
                command_uuid: cmd.command_uuid,
                reason: SyncRejectionReason::PeriodClosed { period },
            },
        );
    }

    let status = tx.get_voucher_status(batch_company_id, cmd.entity_id)?;
    let actual_version = tx
        .get_draft_version(batch_company_id, cmd.entity_id)?
        .unwrap_or(0);

    if matches!(
        status,
        Some(VoucherStatus::Posted { .. } | VoucherStatus::Voided { .. })
    ) || actual_version != cmd.expected_version
    {
        return record_outcome_only(
            tx,
            batch_company_id,
            batch_device_id,
            session_actor,
            cmd,
            server_now,
            CommandOutcome::Conflict {
                command_uuid: cmd.command_uuid,
                conflict: SyncConflict {
                    entity_id: cmd.entity_id,
                    expected_version: cmd.expected_version,
                    actual_version,
                },
            },
        );
    }

    let next_version = actual_version + 1;
    let draft = SyncedDraftRecord {
        voucher_id: VoucherId(cmd.entity_id),
        company_id: batch_company_id,
        voucher_type: validated.voucher_type,
        period_year: validated.period_year,
        period_month: validated.period_month,
        posting_date: validated.posting_date,
        description: validated.description,
        intercompany: validated.intercompany,
        maker_id: session_actor,
        created_at: server_now.to_owned(),
        lines: validated.lines,
    };

    tx.upsert_synced_draft(&draft, next_version)?;
    let seq = tx.next_server_seq(batch_company_id)?;
    let outcome = CommandOutcome::Accepted {
        command_uuid: cmd.command_uuid,
        entity_id: cmd.entity_id,
        server_version: next_version,
        server_seq: seq,
        accepted_at: server_now.to_owned(),
    };
    tx.record_inbox_outcome(
        batch_company_id,
        cmd.command_uuid,
        batch_device_id,
        session_actor,
        cmd.entity_id,
        seq,
        &outcome,
        server_now,
    )?;

    let period_label = format!("{:04}-{:02}", draft.period_year, draft.period_month);
    let details = format_accept_audit_json(
        cmd,
        batch_device_id,
        &draft,
        &period_label,
        validated.total_amount,
        next_version,
        seq,
        server_now,
    );
    tx.record_audit(
        Some(batch_company_id),
        session_actor,
        "SYNC_ACCEPT_DRAFT",
        "voucher",
        &cmd.entity_id.to_string(),
        &details,
        server_now,
    )?;

    Ok(outcome)
}

struct ValidatedDraft {
    voucher_type: String,
    period_year: i32,
    period_month: u8,
    posting_date: String,
    description: String,
    intercompany: bool,
    lines: Vec<StoredVoucherLine>,
    total_amount: Money,
}

fn validate_command_payload(
    tx: &dyn SyncInboxTx,
    company_id: CompanyId,
    cmd: &OutboxCommand,
) -> Result<ValidatedDraft, String> {
    if cmd.entity_type.trim().is_empty() {
        return Err("entity_type must not be empty".to_owned());
    }
    if cmd.expected_version < 0 {
        return Err("expected_version must be >= 0".to_owned());
    }

    let SyncPayload::UpsertVoucherDraft {
        voucher_type,
        posting_date,
        description,
        intercompany,
        lines,
    } = &cmd.payload;

    let normalized_type = normalize_voucher_type(voucher_type).map_err(|e| e.to_string())?;
    let (normalized_date, period_year, period_month) =
        parse_posting_date(posting_date).map_err(|e| e.to_string())?;
    validate_period_ym(period_year, period_month).map_err(|e| e.to_string())?;
    let stored_lines = to_stored_lines(lines)?;
    let total_amount = validate_stored_lines(&stored_lines).map_err(|e| e.to_string())?;

    let mut checked = BTreeSet::new();
    for line in &stored_lines {
        if checked.insert(line.account_code.as_str()) {
            let exists = tx
                .account_exists(company_id, &line.account_code)
                .map_err(|e| e.to_string())?;
            if !exists {
                return Err(format!(
                    "account_code '{}' does not exist in chart of accounts",
                    line.account_code
                ));
            }
        }
    }

    Ok(ValidatedDraft {
        voucher_type: normalized_type,
        period_year,
        period_month,
        posting_date: normalized_date,
        description: description.clone(),
        intercompany: *intercompany,
        lines: stored_lines,
        total_amount,
    })
}

fn to_stored_lines(lines: &[SyncVoucherLine]) -> Result<Vec<StoredVoucherLine>, String> {
    let mut stored = Vec::with_capacity(lines.len());
    for (idx, line) in lines.iter().enumerate() {
        let line_no = u32::try_from(idx + 1).map_err(|_| "too many voucher lines".to_owned())?;
        stored.push(StoredVoucherLine {
            line_no,
            account_code: line.account_code.trim().to_owned(),
            currency_code: line.currency_code.trim().to_ascii_uppercase(),
            orig_amount: line.orig_amount,
            fx_rate: line.fx_rate,
            debit: line.debit,
            credit: line.credit,
            dim_dept: line.dim_dept.clone(),
            dim_project: line.dim_project.clone(),
            branch_id: line.branch_id.clone(),
        });
    }
    Ok(stored)
}

fn record_outcome_only(
    tx: &mut dyn SyncInboxTx,
    company_id: CompanyId,
    device_id: &str,
    actor_id: UserId,
    cmd: &OutboxCommand,
    server_now: &str,
    outcome: CommandOutcome,
) -> Result<CommandOutcome, SyncError> {
    let seq = tx.next_server_seq(company_id)?;
    tx.record_inbox_outcome(
        company_id,
        cmd.command_uuid,
        device_id,
        actor_id,
        cmd.entity_id,
        seq,
        &outcome,
        server_now,
    )?;
    Ok(outcome)
}

#[allow(clippy::too_many_arguments)]
fn format_accept_audit_json(
    cmd: &OutboxCommand,
    device_id: &str,
    draft: &SyncedDraftRecord,
    period_label: &str,
    total_amount: Money,
    server_version: i64,
    server_seq: i64,
    accepted_at: &str,
) -> String {
    format!(
        "{{\"command_uuid\":\"{}\",\"device_id\":\"{}\",\"voucher_type\":\"{}\",\"posting_date\":\"{}\",\"period\":\"{}\",\"total_amount\":\"{}\",\"server_version\":{},\"server_seq\":{},\"accepted_at\":\"{}\"}}",
        json_escape(&cmd.command_uuid.to_string()),
        json_escape(device_id),
        json_escape(&draft.voucher_type),
        json_escape(&draft.posting_date),
        json_escape(period_label),
        json_escape(&total_amount.to_string()),
        server_version,
        server_seq,
        json_escape(accepted_at),
    )
}
