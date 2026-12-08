//! Gate 2 adversarial concurrency, intra-batch, and restore_epoch probes for Sync.

use std::sync::{Arc, Barrier};
use std::thread;

use app::gl::dto::{ActorContext, PostVoucherInput};
use app::gl::{GlService, GlUseCases};
use app::ports::Clock;
use domain::auth::Role;
use domain::gl::account::AccountingRegime;
use domain::{CompanyId, Money, UserId, VoucherId};
use rusqlite::Error as SqliteError;
use store_sqlite::StoreError;
use store_sqlite::backup::bump_restore_epoch;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::gl::{SqliteGlUnitOfWork, default_coa_seed, seed_company_gl};
use store_sqlite::pool::ClientPool;
use store_sqlite::sync::{SqliteOutboxStore, SqliteSyncInboxUow};
use sync::{
    CommandOutcome, InboxEngine, OutboxCommand, OutboxEngine, SyncBatchRequest, SyncBatchResponse,
    SyncCommandState, SyncConflict, SyncPayload, SyncVoucherLine,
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
    Money::parse_exact(raw).expect("valid decimal")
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

fn make_cmd(
    command_uuid: Uuid,
    company_id: CompanyId,
    device_id: &str,
    actor_id: UserId,
    entity_id: Uuid,
    expected_version: i64,
    amount: &str,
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
            posting_date: "2027-07-15".to_owned(),
            description: "Adversarial sync draft".to_owned(),
            intercompany: false,
            lines: two_lines(amount),
        },
        state: SyncCommandState::LocalDraft,
        attempt_count: 0,
    }
}

#[test]
fn concurrent_inbox_identical_command_uuid_and_competing_entity_edits() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xD101));
    let actor = UserId(Uuid::from_u128(0xB101));

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        default_coa_seed(AccountingRegime::Tt99_2025),
    )
    .expect("seed gl");

    let uow = Arc::new(SqliteSyncInboxUow::new(Arc::clone(&pool)));

    // Part A: 4 threads concurrently replay the exact same command_uuid.
    let shared_cmd_uuid = Uuid::from_u128(0xE101);
    let shared_entity_id = Uuid::from_u128(0xF101);
    let barrier_a = Arc::new(Barrier::new(4));
    let mut handles_a = Vec::new();
    for idx in 0..4_u128 {
        let u = Arc::clone(&uow);
        let b = Arc::clone(&barrier_a);
        handles_a.push(thread::spawn(move || {
            let clock = FixedClock("2027-07-15T09:00:00Z");
            let req = SyncBatchRequest {
                company_id: cid,
                device_id: format!("dev-{idx}"),
                client_epoch: 1,
                last_server_seq: 0,
                commands: vec![make_cmd(
                    shared_cmd_uuid,
                    cid,
                    &format!("dev-{idx}"),
                    actor,
                    shared_entity_id,
                    0,
                    "100000",
                )],
            };
            b.wait();
            InboxEngine::process_batch(u.as_ref(), &clock, actor, req).expect("process")
        }));
    }
    let mut outcomes_a = Vec::new();
    for h in handles_a {
        match h.join().expect("join A") {
            SyncBatchResponse::Applied { outcomes, .. } => {
                assert_eq!(outcomes.len(), 1);
                outcomes_a.push(outcomes[0].clone());
            }
            other => panic!("expected Applied, got {other:?}"),
        }
    }
    assert!(matches!(
        &outcomes_a[0],
        CommandOutcome::Accepted {
            server_version: 1,
            server_seq: 1,
            ..
        }
    ));
    for out in &outcomes_a[1..] {
        assert_eq!(out, &outcomes_a[0]);
    }

    // Part B: 4 threads race with DIFFERENT command_uuids on the SAME entity_id (expected_version = 0).
    let raced_entity_id = Uuid::from_u128(0xF102);
    let barrier_b = Arc::new(Barrier::new(4));
    let mut handles_b = Vec::new();
    for idx in 0..4_u128 {
        let u = Arc::clone(&uow);
        let b = Arc::clone(&barrier_b);
        handles_b.push(thread::spawn(move || {
            let clock = FixedClock("2027-07-15T09:01:00Z");
            let req = SyncBatchRequest {
                company_id: cid,
                device_id: format!("racer-{idx}"),
                client_epoch: 1,
                last_server_seq: 1,
                commands: vec![make_cmd(
                    Uuid::from_u128(0xE200 + idx),
                    cid,
                    &format!("racer-{idx}"),
                    actor,
                    raced_entity_id,
                    0,
                    "250000",
                )],
            };
            b.wait();
            InboxEngine::process_batch(u.as_ref(), &clock, actor, req).expect("process")
        }));
    }

    let mut accepted = 0;
    let mut conflicts = 0;
    for h in handles_b {
        match h.join().expect("join B") {
            SyncBatchResponse::Applied { outcomes, .. } => {
                assert_eq!(outcomes.len(), 1);
                match &outcomes[0] {
                    CommandOutcome::Accepted {
                        server_version: 1, ..
                    } => accepted += 1,
                    CommandOutcome::Conflict {
                        conflict:
                            SyncConflict {
                                entity_id,
                                expected_version: 0,
                                actual_version: 1,
                            },
                        ..
                    } if *entity_id == raced_entity_id => conflicts += 1,
                    other => panic!("unexpected outcome: {other:?}"),
                }
            }
            other => panic!("expected Applied, got {other:?}"),
        }
    }
    assert_eq!(accepted, 1);
    assert_eq!(conflicts, 3);

    let reader = pool.reader(&cid.0.to_string()).expect("reader");
    let conn = reader.lock().expect("lock");
    let audit_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM audit_logs WHERE action = 'SYNC_ACCEPT_DRAFT'",
            [],
            |r| r.get(0),
        )
        .expect("audit count");
    assert_eq!(audit_count, 2);
}

#[test]
fn intra_batch_same_entity_version_progression_and_duplicate_uuid() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xD102));
    let actor = UserId(Uuid::from_u128(0xB102));
    let clock = FixedClock("2027-07-15T10:00:00Z");

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        default_coa_seed(AccountingRegime::Tt99_2025),
    )
    .expect("seed gl");

    let uow = SqliteSyncInboxUow::new(Arc::clone(&pool));
    let entity_id = Uuid::from_u128(0xF201);
    let cmd1_uuid = Uuid::from_u128(0xE301);
    let cmd2_uuid = Uuid::from_u128(0xE302);
    let cmd3_uuid = Uuid::from_u128(0xE303);

    let cmd1 = make_cmd(cmd1_uuid, cid, "dev-1", actor, entity_id, 0, "100000");
    let cmd2 = make_cmd(cmd2_uuid, cid, "dev-1", actor, entity_id, 1, "200000");
    let cmd1_dup = cmd1.clone();
    let cmd3_stale = make_cmd(cmd3_uuid, cid, "dev-1", actor, entity_id, 1, "999000");

    let resp = InboxEngine::process_batch(
        &uow,
        &clock,
        actor,
        SyncBatchRequest {
            company_id: cid,
            device_id: "dev-1".to_owned(),
            client_epoch: 1,
            last_server_seq: 0,
            commands: vec![cmd1, cmd2, cmd1_dup, cmd3_stale],
        },
    )
    .expect("intra batch");

    match resp {
        SyncBatchResponse::Applied {
            new_server_seq,
            outcomes,
            ..
        } => {
            assert_eq!(new_server_seq, 3);
            assert_eq!(outcomes.len(), 4);
            assert!(matches!(
                outcomes[0],
                CommandOutcome::Accepted {
                    command_uuid,
                    server_version: 1,
                    server_seq: 1,
                    ..
                } if command_uuid == cmd1_uuid
            ));
            assert!(matches!(
                outcomes[1],
                CommandOutcome::Accepted {
                    command_uuid,
                    server_version: 2,
                    server_seq: 2,
                    ..
                } if command_uuid == cmd2_uuid
            ));
            // Intra-batch duplicate UUID replays outcome[0] cleanly without PK error!
            assert_eq!(outcomes[2], outcomes[0]);
            // Stale expected_version = 1 sees intra-batch version = 2 -> Conflict!
            assert!(matches!(
                outcomes[3],
                CommandOutcome::Conflict {
                    command_uuid,
                    conflict: SyncConflict {
                        expected_version: 1,
                        actual_version: 2,
                        ..
                    },
                } if command_uuid == cmd3_uuid
            ));
        }
        other => panic!("expected Applied, got {other:?}"),
    }
}

#[test]
fn resync_required_followed_by_new_draft_and_retry_on_sqlite_outbox() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xD103));
    let actor = UserId(Uuid::from_u128(0xB103));
    let device_id = "pc-resync";
    let clock = FixedClock("2027-07-15T11:00:00Z");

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
    let outbox_store = SqliteOutboxStore::open(
        &dir.path().join("outbox_resync.db"),
        &SqliteConfig::default(),
    )
    .expect("open outbox");
    let outbox = OutboxEngine::new(outbox_store);

    let cmd1_uuid = Uuid::from_u128(0xE401);
    let ent1_id = Uuid::from_u128(0xF401);
    outbox
        .enqueue_draft(make_cmd(
            cmd1_uuid, cid, device_id, actor, ent1_id, 0, "150000",
        ))
        .expect("enqueue 1");
    outbox.mark_pending(cmd1_uuid).expect("pending 1");
    let stale_batch = outbox
        .take_pending_batch(cid, device_id, 10)
        .expect("take 1");

    // Bump server restore_epoch 1 -> 2.
    let writer = pool.writer(&cid.0.to_string()).expect("writer");
    assert_eq!(writer.write_immediate(bump_restore_epoch).expect("bump"), 2);

    let resync =
        InboxEngine::process_batch(&inbox_uow, &clock, actor, stale_batch).expect("resync");
    assert!(matches!(
        resync,
        SyncBatchResponse::ResyncRequired {
            server_epoch: 2,
            ..
        }
    ));

    outbox
        .apply_batch_response(device_id, &resync)
        .expect("apply resync");
    let cp = outbox.checkpoint(cid, device_id).expect("checkpoint");
    assert_eq!(cp.known_epoch, 2);
    assert_eq!(cp.last_server_seq, 0);

    // Enqueue a second draft AFTER ResyncRequired (even if caller passes client_epoch = 1).
    let cmd2_uuid = Uuid::from_u128(0xE402);
    let ent2_id = Uuid::from_u128(0xF402);
    outbox
        .enqueue_draft(make_cmd(
            cmd2_uuid, cid, device_id, actor, ent2_id, 0, "250000",
        ))
        .expect("enqueue 2");
    outbox.mark_pending(cmd2_uuid).expect("pending 2");

    let retry_batch = outbox
        .take_pending_batch(cid, device_id, 10)
        .expect("take retry");
    assert_eq!(retry_batch.client_epoch, 2);
    assert_eq!(retry_batch.commands.len(), 2);
    assert!(retry_batch.commands.iter().all(|c| c.client_epoch == 2));

    let applied = InboxEngine::process_batch(&inbox_uow, &clock, actor, retry_batch).expect("ok");
    assert!(matches!(
        applied,
        SyncBatchResponse::Applied {
            server_epoch: 2,
            new_server_seq: 2,
            ref outcomes,
            ..
        } if outcomes.len() == 2
            && matches!(outcomes[0], CommandOutcome::Accepted { .. })
            && matches!(outcomes[1], CommandOutcome::Accepted { .. })
    ));
}

#[test]
fn migration_0006_trigger_allows_draft_line_delete_and_blocks_posted_line_delete() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::from_u128(0xD104));
    let maker = UserId(Uuid::from_u128(0xB104));
    let chief = UserId(Uuid::from_u128(0xB105));
    let clock: Arc<dyn Clock> = Arc::new(FixedClock("2027-07-15T12:00:00Z"));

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
    let entity_id = Uuid::from_u128(0xF501);
    InboxEngine::process_batch(
        &inbox_uow,
        clock.as_ref(),
        maker,
        SyncBatchRequest {
            company_id: cid,
            device_id: "dev-trig".to_owned(),
            client_epoch: 1,
            last_server_seq: 0,
            commands: vec![make_cmd(
                Uuid::from_u128(0xE501),
                cid,
                "dev-trig",
                maker,
                entity_id,
                0,
                "100000",
            )],
        },
    )
    .expect("create draft");

    // Direct DELETE on DRAFT voucher_lines succeeds (needed by upsert_synced_draft).
    let writer = pool.writer(&cid.0.to_string()).expect("writer");
    let vid_str = entity_id.to_string();
    let vid_clone = vid_str.clone();
    let deleted_draft_lines = writer
        .write_immediate(move |tx| {
            let n = tx.execute(
                "DELETE FROM voucher_lines WHERE voucher_id = ?1",
                [vid_clone],
            )?;
            Ok(n)
        })
        .expect("draft line delete permitted");
    assert_eq!(deleted_draft_lines, 2);

    // Re-populate lines via v2 sync edit, then post centrally.
    InboxEngine::process_batch(
        &inbox_uow,
        clock.as_ref(),
        maker,
        SyncBatchRequest {
            company_id: cid,
            device_id: "dev-trig".to_owned(),
            client_epoch: 1,
            last_server_seq: 1,
            commands: vec![make_cmd(
                Uuid::from_u128(0xE502),
                cid,
                "dev-trig",
                maker,
                entity_id,
                1,
                "300000",
            )],
        },
    )
    .expect("v2 draft");

    let gl_svc = GlService::new(
        SqliteGlUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock)),
        Arc::clone(&clock),
    );
    gl_svc
        .post_voucher(
            ActorContext {
                company_id: cid,
                user_id: chief,
                role: Role::ChiefAccountant,
            },
            PostVoucherInput {
                voucher_id: VoucherId(entity_id),
            },
        )
        .expect("post centrally");

    // Direct DELETE on POSTED voucher_lines MUST abort via trg_voucher_lines_no_delete!
    let del_posted = writer.write_immediate(move |tx| {
        tx.execute("DELETE FROM voucher_lines WHERE voucher_id = ?1", [vid_str])?;
        Ok(())
    });
    assert!(matches!(
        del_posted,
        Err(StoreError::Sqlite(SqliteError::SqliteFailure(_, _)))
    ));
}
