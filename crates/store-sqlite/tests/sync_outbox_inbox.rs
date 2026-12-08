use std::sync::Arc;

use app::gl::dto::{ActorContext, PostVoucherInput, VoidVoucherInput};
use app::gl::{GlService, GlUseCases};
use app::ports::Clock;
use domain::auth::Role;
use domain::gl::VoucherStatus;
use domain::gl::account::AccountingRegime;
use domain::{CompanyId, Money, UserId};
use rusqlite::Error as SqliteError;
use store_sqlite::StoreError;
use store_sqlite::backup::bump_restore_epoch;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::gl::{SqliteGlUnitOfWork, default_coa_seed, seed_company_gl};
use store_sqlite::pool::ClientPool;
use store_sqlite::sync::{SqliteOutboxStore, SqliteSyncInboxUow};
use sync::{
    CommandOutcome, InboxEngine, OutboxCommand, OutboxEngine, OutboxStore, SyncBatchRequest,
    SyncBatchResponse, SyncCommandState, SyncConflict, SyncPayload, SyncRejectionReason,
    SyncVoucherLine,
};
use tempfile::tempdir;
use uuid::Uuid;

struct FixedClock(&'static str);

impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        self.0.to_owned()
    }
}

fn money(raw: &str) -> Money {
    Money::parse_exact(raw).expect("valid test decimal")
}

fn two_lines(amount: &str) -> Vec<SyncVoucherLine> {
    let amt = money(amount);
    let one = money("1");
    vec![
        SyncVoucherLine {
            account_code: "1111".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: amt,
            fx_rate: one,
            debit: amt,
            credit: Money::ZERO,
            dim_dept: None,
            dim_project: None,
            branch_id: None,
        },
        SyncVoucherLine {
            account_code: "5111".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: amt,
            fx_rate: one,
            debit: Money::ZERO,
            credit: amt,
            dim_dept: None,
            dim_project: None,
            branch_id: None,
        },
    ]
}

#[allow(clippy::too_many_arguments)]
fn make_cmd(
    command_uuid: Uuid,
    company_id: CompanyId,
    device_id: &str,
    actor_id: UserId,
    entity_id: Uuid,
    expected_version: i64,
    posting_date: &str,
    lines: Vec<SyncVoucherLine>,
) -> OutboxCommand {
    OutboxCommand {
        command_uuid,
        company_id,
        device_id: device_id.to_owned(),
        actor_id,
        entity_type: "voucher_draft".to_owned(),
        entity_id,
        expected_version,
        client_epoch: 1,
        client_created_at_hint: "2027-07-15T08:00:00Z".to_owned(),
        payload: SyncPayload::UpsertVoucherDraft {
            voucher_type: "PKT".to_owned(),
            posting_date: posting_date.to_owned(),
            description: "Offline sync draft".to_owned(),
            intercompany: false,
            lines,
        },
        state: SyncCommandState::LocalDraft,
        attempt_count: 0,
    }
}

#[test]
fn sqlite_sync_5x_uuid_replay_idempotency_and_outbox_durability() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xD001));
    let actor = UserId(Uuid::from_u128(0xB001));
    let device_id = "tablet-01";
    let outbox_path = dir.path().join("workstation_outbox.db");

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        default_coa_seed(AccountingRegime::Tt99_2025),
    )
    .expect("seed gl");

    let inbox_uow = SqliteSyncInboxUow::new(Arc::clone(&pool));
    let outbox_store =
        SqliteOutboxStore::open(&outbox_path, &SqliteConfig::default()).expect("open outbox");
    let outbox = OutboxEngine::new(outbox_store);
    let clock = FixedClock("2027-07-15T09:00:00Z");

    let cmd_uuid = Uuid::from_u128(0xE001);
    let entity_id = Uuid::from_u128(0xF001);
    outbox
        .enqueue_draft(make_cmd(
            cmd_uuid,
            cid,
            device_id,
            actor,
            entity_id,
            0,
            "2027-07-15",
            two_lines("500000"),
        ))
        .expect("enqueue");
    outbox.mark_pending(cmd_uuid).expect("mark_pending");

    let initial_req = outbox
        .take_pending_batch(cid, device_id, 10)
        .expect("take_pending_batch");

    let mut outcomes = Vec::new();
    for attempt in 0..5 {
        let req = if attempt == 0 {
            initial_req.clone()
        } else {
            outbox
                .take_inflight_or_pending(cid, device_id, 10)
                .expect("retry take_inflight_or_pending")
        };
        let resp = InboxEngine::process_batch(&inbox_uow, &clock, actor, req).expect("process");
        match resp {
            SyncBatchResponse::Applied {
                outcomes: batch_outcomes,
                ..
            } => {
                assert_eq!(batch_outcomes.len(), 1);
                outcomes.push(batch_outcomes[0].clone());
            }
            other => panic!("expected Applied, got {other:?}"),
        }
    }

    for outcome in &outcomes[1..] {
        assert_eq!(outcome, &outcomes[0]);
    }
    assert!(matches!(
        &outcomes[0],
        CommandOutcome::Accepted {
            server_version: 1,
            server_seq: 1,
            ..
        }
    ));

    outbox
        .apply_batch_response(
            device_id,
            &SyncBatchResponse::Applied {
                company_id: cid,
                server_epoch: 1,
                new_server_seq: 1,
                outcomes,
            },
        )
        .expect("apply_batch_response");

    // Re-open SqliteOutboxStore from disk to confirm durable state + checkpoint persistence.
    drop(outbox);
    let reopened =
        SqliteOutboxStore::open(&outbox_path, &SqliteConfig::default()).expect("reopen outbox");
    let cp = reopened.checkpoint(cid, device_id).expect("checkpoint");
    assert_eq!(cp.known_epoch, 1);
    assert_eq!(cp.last_server_seq, 1);
    let persisted_cmd = reopened
        .get_command(cmd_uuid)
        .expect("get_command")
        .expect("exists");
    assert_eq!(persisted_cmd.state, SyncCommandState::Accepted);

    let reader = pool.reader(&cid.0.to_string()).expect("reader");
    let conn = reader.lock().expect("lock");
    let (status, vnum): (String, Option<String>) = conn
        .query_row(
            "SELECT status, voucher_number FROM vouchers WHERE id = ?1",
            [entity_id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .expect("voucher row");
    assert_eq!(status, "DRAFT");
    assert_eq!(vnum, None);

    let line_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM voucher_lines WHERE voucher_id = ?1",
            [entity_id.to_string()],
            |r| r.get(0),
        )
        .expect("line count");
    assert_eq!(line_count, 2);

    let inbox_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM sync_inbox", [], |r| r.get(0))
        .expect("inbox count");
    assert_eq!(inbox_count, 1);

    let audit_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM audit_logs WHERE action = 'SYNC_ACCEPT_DRAFT'",
            [],
            |r| r.get(0),
        )
        .expect("audit count");
    assert_eq!(audit_count, 1);
}

#[test]
fn sqlite_sync_draft_line_reduction_and_posted_voided_guards() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xD002));
    let maker = UserId(Uuid::from_u128(0xB011));
    let chief = UserId(Uuid::from_u128(0xB012));
    let clock: Arc<dyn Clock> = Arc::new(FixedClock("2027-07-15T10:00:00Z"));

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        default_coa_seed(AccountingRegime::Tt99_2025),
    )
    .expect("seed gl");

    let inbox_uow = SqliteSyncInboxUow::new(Arc::clone(&pool));
    let gl_svc = GlService::new(
        SqliteGlUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock)),
        Arc::clone(&clock),
    );

    let entity_id = Uuid::from_u128(0xF010);
    let three_lines = vec![
        SyncVoucherLine {
            account_code: "1111".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: money("100000"),
            fx_rate: money("1"),
            debit: money("100000"),
            credit: Money::ZERO,
            dim_dept: None,
            dim_project: None,
            branch_id: None,
        },
        SyncVoucherLine {
            account_code: "5111".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: money("60000"),
            fx_rate: money("1"),
            debit: Money::ZERO,
            credit: money("60000"),
            dim_dept: None,
            dim_project: None,
            branch_id: None,
        },
        SyncVoucherLine {
            account_code: "131".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: money("40000"),
            fx_rate: money("1"),
            debit: Money::ZERO,
            credit: money("40000"),
            dim_dept: None,
            dim_project: None,
            branch_id: None,
        },
    ];

    // v1 with 3 lines.
    let r1 = InboxEngine::process_batch(
        &inbox_uow,
        clock.as_ref(),
        maker,
        SyncBatchRequest {
            company_id: cid,
            device_id: "dev-1".to_owned(),
            client_epoch: 1,
            last_server_seq: 0,
            commands: vec![make_cmd(
                Uuid::from_u128(0xE010),
                cid,
                "dev-1",
                maker,
                entity_id,
                0,
                "2027-07-15",
                three_lines,
            )],
        },
    )
    .expect("v1");
    assert!(matches!(r1, SyncBatchResponse::Applied { .. }));

    // v2 reduces line count from 3 -> 2 (must succeed under 0006 trg_voucher_lines_no_delete).
    let r2 = InboxEngine::process_batch(
        &inbox_uow,
        clock.as_ref(),
        maker,
        SyncBatchRequest {
            company_id: cid,
            device_id: "dev-1".to_owned(),
            client_epoch: 1,
            last_server_seq: 1,
            commands: vec![make_cmd(
                Uuid::from_u128(0xE011),
                cid,
                "dev-1",
                maker,
                entity_id,
                1,
                "2027-07-15",
                two_lines("200000"),
            )],
        },
    )
    .expect("v2");
    assert!(matches!(
        r2,
        SyncBatchResponse::Applied { ref outcomes, .. }
            if matches!(
                outcomes.as_slice(),
                [CommandOutcome::Accepted { server_version: 2, .. }]
            )
    ));

    // Stale expected_version = 1 returns Conflict(expected=1, actual=2).
    let r_conflict = InboxEngine::process_batch(
        &inbox_uow,
        clock.as_ref(),
        maker,
        SyncBatchRequest {
            company_id: cid,
            device_id: "dev-2".to_owned(),
            client_epoch: 1,
            last_server_seq: 1,
            commands: vec![make_cmd(
                Uuid::from_u128(0xE012),
                cid,
                "dev-2",
                maker,
                entity_id,
                1,
                "2027-07-15",
                two_lines("999000"),
            )],
        },
    )
    .expect("stale conflict");
    assert!(matches!(
        r_conflict,
        SyncBatchResponse::Applied { ref outcomes, .. }
            if matches!(
                outcomes.as_slice(),
                [CommandOutcome::Conflict {
                    conflict: SyncConflict {
                        expected_version: 1,
                        actual_version: 2,
                        ..
                    },
                    ..
                }]
            )
    ));

    // Post centrally via GL service -> status becomes POSTED.
    let posted = gl_svc
        .post_voucher(
            ActorContext {
                company_id: cid,
                user_id: chief,
                role: Role::ChiefAccountant,
            },
            PostVoucherInput {
                voucher_id: domain::VoucherId(entity_id),
            },
        )
        .expect("post centrally");
    assert!(matches!(posted.status, VoucherStatus::Posted { .. }));

    // Trigger trg_voucher_lines_no_delete MUST abort DELETE on POSTED voucher_lines!
    let writer = pool.writer(&cid.0.to_string()).expect("writer");
    let del_posted = writer.write_immediate(move |tx| {
        tx.execute(
            "DELETE FROM voucher_lines WHERE voucher_id = ?1",
            [entity_id.to_string()],
        )?;
        Ok(())
    });
    assert!(matches!(
        del_posted,
        Err(StoreError::Sqlite(SqliteError::SqliteFailure(_, _)))
    ));

    // Offline edit against POSTED voucher returns Conflict even with expected_version = 2.
    let r_posted_guard = InboxEngine::process_batch(
        &inbox_uow,
        clock.as_ref(),
        maker,
        SyncBatchRequest {
            company_id: cid,
            device_id: "dev-1".to_owned(),
            client_epoch: 1,
            last_server_seq: 2,
            commands: vec![make_cmd(
                Uuid::from_u128(0xE013),
                cid,
                "dev-1",
                maker,
                entity_id,
                2,
                "2027-07-15",
                two_lines("300000"),
            )],
        },
    )
    .expect("posted guard");
    assert!(matches!(
        r_posted_guard,
        SyncBatchResponse::Applied { ref outcomes, .. }
            if matches!(outcomes.as_slice(), [CommandOutcome::Conflict { .. }])
    ));

    // Void centrally via GL service -> offline edit against VOIDED voucher also returns Conflict.
    gl_svc
        .void_voucher(
            ActorContext {
                company_id: cid,
                user_id: chief,
                role: Role::ChiefAccountant,
            },
            VoidVoucherInput {
                voucher_id: domain::VoucherId(entity_id),
                reason: "Reversed".to_owned(),
            },
        )
        .expect("void centrally");

    let r_voided_guard = InboxEngine::process_batch(
        &inbox_uow,
        clock.as_ref(),
        maker,
        SyncBatchRequest {
            company_id: cid,
            device_id: "dev-1".to_owned(),
            client_epoch: 1,
            last_server_seq: 3,
            commands: vec![make_cmd(
                Uuid::from_u128(0xE014),
                cid,
                "dev-1",
                maker,
                entity_id,
                2,
                "2027-07-15",
                two_lines("400000"),
            )],
        },
    )
    .expect("voided guard");
    assert!(matches!(
        r_voided_guard,
        SyncBatchResponse::Applied { ref outcomes, .. }
            if matches!(outcomes.as_slice(), [CommandOutcome::Conflict { .. }])
    ));
}

#[test]
fn sqlite_sync_closed_period_rejection_and_restore_epoch_resync() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xD003));
    let actor = UserId(Uuid::from_u128(0xB021));
    let chief = UserId(Uuid::from_u128(0xB022));
    let device_id = "pc-01";
    let clock: Arc<dyn Clock> = Arc::new(FixedClock("2027-08-05T10:00:00Z"));

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        default_coa_seed(AccountingRegime::Tt99_2025),
    )
    .expect("seed gl");

    let gl_svc = GlService::new(
        SqliteGlUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock)),
        Arc::clone(&clock),
    );
    gl_svc
        .close_period(
            ActorContext {
                company_id: cid,
                user_id: chief,
                role: Role::ChiefAccountant,
            },
            app::gl::dto::ClosePeriodInput {
                year: 2027,
                month: 7,
            },
        )
        .expect("close 2027-07");

    let inbox_uow = SqliteSyncInboxUow::new(Arc::clone(&pool));
    let outbox_store = SqliteOutboxStore::open(
        &dir.path().join("workstation_epoch.db"),
        &SqliteConfig::default(),
    )
    .expect("open outbox");
    let outbox = OutboxEngine::new(outbox_store);

    // Closed period 2027-07 returns Rejected(PeriodClosed) with zero draft rows.
    let closed_resp = InboxEngine::process_batch(
        &inbox_uow,
        clock.as_ref(),
        actor,
        SyncBatchRequest {
            company_id: cid,
            device_id: device_id.to_owned(),
            client_epoch: 1,
            last_server_seq: 0,
            commands: vec![make_cmd(
                Uuid::from_u128(0xE020),
                cid,
                device_id,
                actor,
                Uuid::from_u128(0xF020),
                0,
                "2027-07-20",
                two_lines("100000"),
            )],
        },
    )
    .expect("closed period batch");
    assert!(matches!(
        closed_resp,
        SyncBatchResponse::Applied { ref outcomes, .. }
            if matches!(
                outcomes.as_slice(),
                [CommandOutcome::Rejected {
                    reason: SyncRejectionReason::PeriodClosed { period },
                    ..
                }] if period == "2027-07"
            )
    ));

    // Queue an open-period (2027-08) draft in Outbox -> take batch at epoch 1.
    let cmd2_uuid = Uuid::from_u128(0xE021);
    let ent2_id = Uuid::from_u128(0xF021);
    outbox
        .enqueue_draft(make_cmd(
            cmd2_uuid,
            cid,
            device_id,
            actor,
            ent2_id,
            0,
            "2027-08-05",
            two_lines("250000"),
        ))
        .expect("enqueue 2");
    outbox.mark_pending(cmd2_uuid).expect("mark pending");
    let stale_batch = outbox
        .take_pending_batch(cid, device_id, 10)
        .expect("take stale batch");
    assert_eq!(stale_batch.client_epoch, 1);

    // Server restore bumps restore_epoch 1 -> 2.
    let writer = pool.writer(&cid.0.to_string()).expect("writer");
    let bumped = writer
        .write_immediate(bump_restore_epoch)
        .expect("bump restore_epoch");
    assert_eq!(bumped, 2);

    // Stale batch hits InboxEngine -> ResyncRequired with ZERO writes to vouchers/sync_inbox/audit_logs.
    let reader = pool.reader(&cid.0.to_string()).expect("reader");
    let (v_before, i_before, a_before): (i64, i64, i64) = {
        let conn = reader.lock().expect("lock");
        (
            conn.query_row("SELECT COUNT(*) FROM vouchers", [], |r| r.get(0))
                .expect("v"),
            conn.query_row("SELECT COUNT(*) FROM sync_inbox", [], |r| r.get(0))
                .expect("i"),
            conn.query_row("SELECT COUNT(*) FROM audit_logs", [], |r| r.get(0))
                .expect("a"),
        )
    };

    let resync_resp =
        InboxEngine::process_batch(&inbox_uow, clock.as_ref(), actor, stale_batch).expect("resync");
    assert!(matches!(
        resync_resp,
        SyncBatchResponse::ResyncRequired {
            company_id,
            client_epoch: 1,
            server_epoch: 2,
            ..
        } if company_id == cid
    ));

    {
        let conn = reader.lock().expect("lock");
        let v_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM vouchers", [], |r| r.get(0))
            .expect("v");
        let i_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM sync_inbox", [], |r| r.get(0))
            .expect("i");
        let a_after: i64 = conn
            .query_row("SELECT COUNT(*) FROM audit_logs", [], |r| r.get(0))
            .expect("a");
        assert_eq!((v_after, i_after, a_after), (v_before, i_before, a_before));
    }

    // Outbox applies ResyncRequired -> resets cursor, updates epoch to 2, retries cleanly.
    outbox
        .apply_batch_response(device_id, &resync_resp)
        .expect("apply resync");
    let cp = outbox.checkpoint(cid, device_id).expect("checkpoint");
    assert_eq!(cp.known_epoch, 2);
    assert_eq!(cp.last_server_seq, 0);

    let retry_batch = outbox
        .take_pending_batch(cid, device_id, 10)
        .expect("take retry");
    assert_eq!(retry_batch.client_epoch, 2);
    assert_eq!(retry_batch.commands.len(), 1);

    let ok_resp =
        InboxEngine::process_batch(&inbox_uow, clock.as_ref(), actor, retry_batch).expect("retry");
    assert!(matches!(
        ok_resp,
        SyncBatchResponse::Applied {
            server_epoch: 2,
            ref outcomes,
            ..
        } if matches!(outcomes.as_slice(), [CommandOutcome::Accepted { .. }])
    ));
    outbox
        .apply_batch_response(device_id, &ok_resp)
        .expect("apply ok");
    assert_eq!(
        outbox
            .store()
            .get_command(cmd2_uuid)
            .expect("get")
            .expect("exists")
            .state,
        SyncCommandState::Accepted
    );
}
