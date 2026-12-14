use std::sync::Mutex;

use app::ports::Clock;
use domain::gl::VoucherStatus;
use domain::{CompanyId, Money, UserId};
use sync::{
    CommandOutcome, InMemorySyncStore, InboxEngine, OutboxCommand, OutboxEngine, OutboxStore,
    SyncBatchRequest, SyncBatchResponse, SyncCommandState, SyncConflict, SyncError, SyncPayload,
    SyncRejectionReason, SyncVoucherLine,
};
use uuid::Uuid;

struct FixedClock {
    now: Mutex<String>,
}

impl FixedClock {
    fn new(now: &str) -> Self {
        Self {
            now: Mutex::new(now.to_owned()),
        }
    }
}

impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        self.now
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

fn uuid_n(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn money(raw: &str) -> Money {
    Money::parse_exact(raw).expect("valid decimal")
}

fn balanced_lines(amount: &str) -> Vec<SyncVoucherLine> {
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
fn make_draft_cmd(
    command_uuid: Uuid,
    company_id: CompanyId,
    device_id: &str,
    actor_id: UserId,
    entity_id: Uuid,
    expected_version: i64,
    posting_date: &str,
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
        client_created_at_hint: "2027-07-15T10:00:00Z".to_owned(),
        payload: SyncPayload::UpsertVoucherDraft {
            voucher_type: "pkt".to_owned(),
            posting_date: posting_date.to_owned(),
            description: "Offline sales draft".to_owned(),
            intercompany: false,
            lines: balanced_lines(amount),
        },
        state: SyncCommandState::LocalDraft,
        attempt_count: 0,
    }
}

#[test]
fn tc_sync_001_state_machine_valid_and_invalid_transitions() {
    let s = SyncCommandState::LocalDraft
        .transition_to(SyncCommandState::PendingSync)
        .expect("LocalDraft -> PendingSync")
        .transition_to(SyncCommandState::Uploading)
        .expect("PendingSync -> Uploading")
        .transition_to(SyncCommandState::Accepted)
        .expect("Uploading -> Accepted")
        .transition_to(SyncCommandState::PostedCentrally)
        .expect("Accepted -> PostedCentrally")
        .transition_to(SyncCommandState::Synchronized)
        .expect("PostedCentrally -> Synchronized");
    assert_eq!(s, SyncCommandState::Synchronized);

    assert_eq!(
        SyncCommandState::Uploading
            .transition_to(SyncCommandState::PendingSync)
            .expect("Uploading -> PendingSync on ResyncRequired"),
        SyncCommandState::PendingSync
    );
    assert_eq!(
        SyncCommandState::Uploading
            .transition_to(SyncCommandState::Rejected)
            .expect("Uploading -> Rejected"),
        SyncCommandState::Rejected
    );
    assert_eq!(
        SyncCommandState::Uploading
            .transition_to(SyncCommandState::Conflict)
            .expect("Uploading -> Conflict"),
        SyncCommandState::Conflict
    );

    let illegal_jumps = [
        (
            SyncCommandState::LocalDraft,
            SyncCommandState::PostedCentrally,
        ),
        (SyncCommandState::LocalDraft, SyncCommandState::Accepted),
        (SyncCommandState::Accepted, SyncCommandState::LocalDraft),
        (SyncCommandState::PendingSync, SyncCommandState::Accepted),
        (SyncCommandState::Rejected, SyncCommandState::Accepted),
        (SyncCommandState::Conflict, SyncCommandState::Accepted),
        (SyncCommandState::Synchronized, SyncCommandState::LocalDraft),
    ];
    for (from, to) in illegal_jumps {
        assert_eq!(
            from.transition_to(to),
            Err(SyncError::InvalidStateTransition { from, to }),
            "expected illegal transition {from} -> {to}"
        );
    }
}

#[test]
fn tc_sync_002_five_times_uuid_replay_idempotency() {
    let company_id = CompanyId::new("0101234501");
    let actor = UserId(uuid_n(10));
    let cmd_uuid = uuid_n(100);
    let entity_id = uuid_n(200);

    let store = InMemorySyncStore::new();
    store.seed_company_accounts(company_id, &["1111", "5111"]);
    let outbox = OutboxEngine::new(store.clone());
    let clock = FixedClock::new("2027-07-15T09:00:00Z");

    let cmd = make_draft_cmd(
        cmd_uuid,
        company_id,
        "dev-1",
        actor,
        entity_id,
        0,
        "2027-07-15",
        "500000",
    );
    outbox.enqueue_draft(cmd).expect("enqueue");
    outbox.mark_pending(cmd_uuid).expect("mark_pending");

    let first_req = outbox
        .take_pending_batch(company_id, "dev-1", 10)
        .expect("take_pending_batch");
    assert_eq!(first_req.commands.len(), 1);
    assert_eq!(first_req.commands[0].state, SyncCommandState::Uploading);

    let mut recorded_outcomes = Vec::new();
    for attempt in 0..5 {
        let req = if attempt == 0 {
            first_req.clone()
        } else {
            // Simulate dropped response: client retries in-flight command with exact same UUID.
            outbox
                .take_inflight_or_pending(company_id, "dev-1", 10)
                .expect("retry take_inflight_or_pending")
        };
        assert_eq!(req.commands[0].command_uuid, cmd_uuid);
        let resp = InboxEngine::process_batch(&store, &clock, actor, req).expect("process_batch");
        match resp {
            SyncBatchResponse::Applied { outcomes, .. } => {
                assert_eq!(outcomes.len(), 1);
                recorded_outcomes.push(outcomes[0].clone());
            }
            other => panic!("unexpected response: {other:?}"),
        }
    }

    for outcome in &recorded_outcomes[1..] {
        assert_eq!(outcome, &recorded_outcomes[0]);
    }
    assert_eq!(store.draft_count(company_id), 1);
    assert_eq!(store.inbox_count(company_id), 1);
    assert_eq!(store.audit_logs(company_id).len(), 1);
}

#[test]
fn tc_sync_003_accepted_is_not_posted_centrally() {
    let company_id = CompanyId::new("0101234502");
    let actor = UserId(uuid_n(20));
    let cmd_uuid = uuid_n(101);
    let entity_id = uuid_n(201);

    let store = InMemorySyncStore::new();
    store.seed_company_accounts(company_id, &["1111", "5111"]);
    let outbox = OutboxEngine::new(store.clone());
    let clock = FixedClock::new("2027-07-15T10:00:00Z");

    outbox
        .enqueue_draft(make_draft_cmd(
            cmd_uuid,
            company_id,
            "dev-1",
            actor,
            entity_id,
            0,
            "2027-07-15",
            "1000000",
        ))
        .expect("enqueue");
    outbox.mark_pending(cmd_uuid).expect("mark_pending");
    let req = outbox
        .take_pending_batch(company_id, "dev-1", 10)
        .expect("take");

    let resp = InboxEngine::process_batch(&store, &clock, actor, req).expect("process");
    outbox
        .apply_batch_response("dev-1", &resp)
        .expect("apply response");

    let draft = store
        .get_draft(company_id, entity_id)
        .expect("draft stored");
    assert_eq!(draft.status, VoucherStatus::Draft);
    assert_eq!(draft.voucher_number, None);
    assert_eq!(draft.version, 1);

    let stored_cmd = store
        .get_command(cmd_uuid)
        .expect("get_command")
        .expect("present");
    assert_eq!(stored_cmd.state, SyncCommandState::Accepted);

    let posted = outbox
        .mark_posted_centrally(cmd_uuid)
        .expect("mark_posted_centrally");
    assert_eq!(posted.state, SyncCommandState::PostedCentrally);
    let synced = outbox
        .mark_synchronized(cmd_uuid)
        .expect("mark_synchronized");
    assert_eq!(synced.state, SyncCommandState::Synchronized);
}

#[test]
fn tc_sync_004_optimistic_version_conflict_and_central_lifecycle_guard() {
    let company_id = CompanyId::new("0101234503");
    let actor_a = UserId(uuid_n(30));
    let actor_b = UserId(uuid_n(31));
    let entity_id = uuid_n(300);

    let store = InMemorySyncStore::new();
    store.seed_company_accounts(company_id, &["1111", "5111"]);
    let clock = FixedClock::new("2027-07-15T11:00:00Z");

    // Seed v1 draft.
    let c1 = make_draft_cmd(
        uuid_n(301),
        company_id,
        "dev-a",
        actor_a,
        entity_id,
        0,
        "2027-07-15",
        "200000",
    );
    let resp1 = InboxEngine::process_batch(
        &store,
        &clock,
        actor_a,
        SyncBatchRequest {
            company_id,
            device_id: "dev-a".to_owned(),
            client_epoch: 1,
            last_server_seq: 0,
            commands: vec![c1],
        },
    )
    .expect("v1");
    assert!(matches!(resp1, SyncBatchResponse::Applied { .. }));

    // Device A updates v1 -> v2.
    let c2 = make_draft_cmd(
        uuid_n(302),
        company_id,
        "dev-a",
        actor_a,
        entity_id,
        1,
        "2027-07-15",
        "300000",
    );
    let resp2 = InboxEngine::process_batch(
        &store,
        &clock,
        actor_a,
        SyncBatchRequest {
            company_id,
            device_id: "dev-a".to_owned(),
            client_epoch: 1,
            last_server_seq: 1,
            commands: vec![c2],
        },
    )
    .expect("v2");
    assert!(matches!(
        resp2,
        SyncBatchResponse::Applied { ref outcomes, .. }
            if matches!(
                outcomes.as_slice(),
                [CommandOutcome::Accepted { server_version: 2, .. }]
            )
    ));

    // Device B sends stale edit with expected_version = 1 -> Conflict(expected=1, actual=2).
    let c3 = make_draft_cmd(
        uuid_n(303),
        company_id,
        "dev-b",
        actor_b,
        entity_id,
        1,
        "2027-07-15",
        "999000",
    );
    let resp3 = InboxEngine::process_batch(
        &store,
        &clock,
        actor_b,
        SyncBatchRequest {
            company_id,
            device_id: "dev-b".to_owned(),
            client_epoch: 1,
            last_server_seq: 1,
            commands: vec![c3],
        },
    )
    .expect("conflict");
    assert!(matches!(
        resp3,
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
    // Verify Device A's v2 edit was not overwritten.
    let draft = store.get_draft(company_id, entity_id).expect("draft");
    assert_eq!(draft.version, 2);
    assert_eq!(draft.record.lines[0].debit, money("300000"));

    // Central posting guards against offline edits even with matching expected_version=2.
    store.set_voucher_status(
        company_id,
        entity_id,
        VoucherStatus::Posted {
            voucher_number: "PKT-202707-0001".to_owned(),
        },
    );
    let c4 = make_draft_cmd(
        uuid_n(304),
        company_id,
        "dev-a",
        actor_a,
        entity_id,
        2,
        "2027-07-15",
        "400000",
    );
    let resp4 = InboxEngine::process_batch(
        &store,
        &clock,
        actor_a,
        SyncBatchRequest {
            company_id,
            device_id: "dev-a".to_owned(),
            client_epoch: 1,
            last_server_seq: 2,
            commands: vec![c4],
        },
    )
    .expect("posted guard");
    assert!(matches!(
        resp4,
        SyncBatchResponse::Applied { ref outcomes, .. }
            if matches!(outcomes.as_slice(), [CommandOutcome::Conflict { .. }])
    ));
    assert_eq!(
        store
            .get_draft(company_id, entity_id)
            .expect("still posted")
            .status,
        VoucherStatus::Posted {
            voucher_number: "PKT-202707-0001".to_owned()
        }
    );

    // Central VOIDED guard also returns Conflict without overwriting.
    store.set_voucher_status(
        company_id,
        entity_id,
        VoucherStatus::Voided {
            voucher_number: "PKT-202707-0001".to_owned(),
            reason: "Reversed".to_owned(),
        },
    );
    let c5 = make_draft_cmd(
        uuid_n(305),
        company_id,
        "dev-a",
        actor_a,
        entity_id,
        2,
        "2027-07-15",
        "450000",
    );
    let resp5 = InboxEngine::process_batch(
        &store,
        &clock,
        actor_a,
        SyncBatchRequest {
            company_id,
            device_id: "dev-a".to_owned(),
            client_epoch: 1,
            last_server_seq: 3,
            commands: vec![c5],
        },
    )
    .expect("voided guard");
    assert!(matches!(
        resp5,
        SyncBatchResponse::Applied { ref outcomes, .. }
            if matches!(outcomes.as_slice(), [CommandOutcome::Conflict { .. }])
    ));
}

#[test]
fn tc_sync_006_closed_period_rejects_offline_sync() {
    let company_id = CompanyId::new("0101234504");
    let actor = UserId(uuid_n(40));

    let store = InMemorySyncStore::new();
    store.seed_company_accounts(company_id, &["1111", "5111"]);
    store.set_period_closed(company_id, 2027, 7, true);
    let clock = FixedClock::new("2027-08-01T00:00:00Z");

    let cmd = make_draft_cmd(
        uuid_n(401),
        company_id,
        "dev-1",
        actor,
        uuid_n(402),
        0,
        "2027-07-20",
        "500000",
    );
    let resp = InboxEngine::process_batch(
        &store,
        &clock,
        actor,
        SyncBatchRequest {
            company_id,
            device_id: "dev-1".to_owned(),
            client_epoch: 1,
            last_server_seq: 0,
            commands: vec![cmd],
        },
    )
    .expect("process");

    assert!(matches!(
        resp,
        SyncBatchResponse::Applied { ref outcomes, .. }
            if matches!(
                outcomes.as_slice(),
                [CommandOutcome::Rejected {
                    reason: SyncRejectionReason::PeriodClosed { period },
                    ..
                }] if period == "2027-07"
            )
    ));
    assert_eq!(store.draft_count(company_id), 0);
}

#[test]
fn tc_sync_007_client_clock_skew_ignored_and_actor_spoofing_rejected() {
    let company_id = CompanyId::new("0101234505");
    let real_actor = UserId(uuid_n(50));
    let spoofed_actor = UserId(uuid_n(51));

    let store = InMemorySyncStore::new();
    store.seed_company_accounts(company_id, &["1111", "5111"]);
    let server_now = "2027-07-15T12:00:00Z";
    let clock = FixedClock::new(server_now);

    let mut skewed_past = make_draft_cmd(
        uuid_n(501),
        company_id,
        "dev-1",
        real_actor,
        uuid_n(601),
        0,
        "2027-07-15",
        "100000",
    );
    skewed_past.client_created_at_hint = "2027-07-13T12:00:00Z".to_owned();

    let mut skewed_future = make_draft_cmd(
        uuid_n(502),
        company_id,
        "dev-1",
        real_actor,
        uuid_n(602),
        0,
        "2027-07-15",
        "200000",
    );
    skewed_future.client_created_at_hint = "2027-07-17T12:00:00Z".to_owned();

    let spoofed_cmd = make_draft_cmd(
        uuid_n(503),
        company_id,
        "dev-1",
        spoofed_actor,
        uuid_n(603),
        0,
        "2027-07-15",
        "300000",
    );

    let resp = InboxEngine::process_batch(
        &store,
        &clock,
        real_actor,
        SyncBatchRequest {
            company_id,
            device_id: "dev-1".to_owned(),
            client_epoch: 1,
            last_server_seq: 0,
            commands: vec![skewed_past, skewed_future, spoofed_cmd],
        },
    )
    .expect("process");

    match resp {
        SyncBatchResponse::Applied { outcomes, .. } => {
            assert_eq!(outcomes.len(), 3);
            assert!(matches!(
                &outcomes[0],
                CommandOutcome::Accepted { accepted_at, .. } if accepted_at == server_now
            ));
            assert!(matches!(
                &outcomes[1],
                CommandOutcome::Accepted { accepted_at, .. } if accepted_at == server_now
            ));
            assert!(matches!(
                &outcomes[2],
                CommandOutcome::Rejected {
                    reason: SyncRejectionReason::Forbidden { .. },
                    ..
                }
            ));
        }
        other => panic!("unexpected response: {other:?}"),
    }

    assert_eq!(store.draft_count(company_id), 2);
    assert_eq!(
        store
            .get_draft(company_id, uuid_n(601))
            .expect("d1")
            .record
            .created_at,
        server_now
    );
    assert_eq!(
        store
            .get_draft(company_id, uuid_n(602))
            .expect("d2")
            .record
            .created_at,
        server_now
    );
    assert!(store.get_draft(company_id, uuid_n(603)).is_none());
    let audits = store.audit_logs(company_id);
    assert_eq!(audits.len(), 2);
    assert!(audits.iter().all(|a| a.created_at == server_now));
}

#[test]
fn tc_sync_010_tenant_mismatch_and_validation_failures() {
    let company_a = CompanyId::new("0101234506");
    let company_b = CompanyId::new("0101234507");
    let actor = UserId(uuid_n(60));

    let store = InMemorySyncStore::new();
    store.seed_company_accounts(company_a, &["1111", "5111"]);
    store.seed_company_accounts(company_b, &["1111", "5111"]);
    let clock = FixedClock::new("2027-07-15T14:00:00Z");

    let cross_tenant_cmd = make_draft_cmd(
        uuid_n(701),
        company_b,
        "dev-1",
        actor,
        uuid_n(801),
        0,
        "2027-07-15",
        "100000",
    );
    let mut bad_account_cmd = make_draft_cmd(
        uuid_n(702),
        company_a,
        "dev-1",
        actor,
        uuid_n(802),
        0,
        "2027-07-15",
        "100000",
    );
    let SyncPayload::UpsertVoucherDraft { lines, .. } = &mut bad_account_cmd.payload;
    lines[0].account_code = "9999".to_owned();

    let resp = InboxEngine::process_batch(
        &store,
        &clock,
        actor,
        SyncBatchRequest {
            company_id: company_a,
            device_id: "dev-1".to_owned(),
            client_epoch: 1,
            last_server_seq: 0,
            commands: vec![cross_tenant_cmd, bad_account_cmd],
        },
    )
    .expect("process");

    match resp {
        SyncBatchResponse::Applied { outcomes, .. } => {
            assert_eq!(outcomes.len(), 2);
            assert!(matches!(
                outcomes[0],
                CommandOutcome::Rejected {
                    reason: SyncRejectionReason::TenantMismatch,
                    ..
                }
            ));
            assert!(matches!(
                outcomes[1],
                CommandOutcome::Rejected {
                    reason: SyncRejectionReason::ValidationFailed { .. },
                    ..
                }
            ));
        }
        other => panic!("unexpected response: {other:?}"),
    }

    assert_eq!(store.draft_count(company_a), 0);
    assert_eq!(store.draft_count(company_b), 0);
}

#[test]
fn protocol_models_round_trip_with_exact_decimal_strings() {
    let company_id = CompanyId::new("0101234511");
    let actor = UserId(uuid_n(12));
    let cmd = make_draft_cmd(
        uuid_n(13),
        company_id,
        "dev-json",
        actor,
        uuid_n(14),
        0,
        "2027-07-15",
        "1250000",
    );
    let req = SyncBatchRequest {
        company_id,
        device_id: "dev-json".to_owned(),
        client_epoch: 1,
        last_server_seq: 0,
        commands: vec![cmd],
    };

    let json = serde_json::to_string(&req).expect("serialize req");
    assert!(json.contains("\"1250000\""));
    let decoded: SyncBatchRequest = serde_json::from_str(&json).expect("deserialize req");
    assert_eq!(decoded, req);

    let resp = SyncBatchResponse::Applied {
        company_id,
        server_epoch: 1,
        new_server_seq: 1,
        outcomes: vec![CommandOutcome::Accepted {
            command_uuid: uuid_n(13),
            entity_id: uuid_n(14),
            server_version: 1,
            server_seq: 1,
            accepted_at: "2027-07-15T12:00:00Z".to_owned(),
        }],
    };
    let resp_json = serde_json::to_string(&resp).expect("serialize resp");
    let decoded_resp: SyncBatchResponse =
        serde_json::from_str(&resp_json).expect("deserialize resp");
    assert_eq!(decoded_resp, resp);
}
