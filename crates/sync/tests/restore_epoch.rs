use app::ports::Clock;
use domain::{CompanyId, Money, UserId};
use sync::{
    CommandOutcome, InMemorySyncStore, InboxEngine, OutboxCommand, OutboxEngine, OutboxStore,
    SyncBatchResponse, SyncCommandState, SyncPayload, SyncVoucherLine,
};
use uuid::Uuid;

struct FixedClock(&'static str);

impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        self.0.to_owned()
    }
}

fn uuid_n(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

fn money(raw: &str) -> Money {
    Money::parse_exact(raw).expect("valid decimal")
}

fn draft_cmd(
    command_uuid: Uuid,
    company_id: CompanyId,
    device_id: &str,
    actor_id: UserId,
    entity_id: Uuid,
    amount: &str,
) -> OutboxCommand {
    let amt = money(amount);
    let one = money("1");
    OutboxCommand {
        command_uuid,
        company_id,
        device_id: device_id.to_owned(),
        actor_id,
        entity_type: "voucher_draft".to_owned(),
        entity_id,
        expected_version: 0,
        client_epoch: 1,
        client_created_at_hint: "2027-07-15T08:00:00Z".to_owned(),
        payload: SyncPayload::UpsertVoucherDraft {
            voucher_type: "PKT".to_owned(),
            posting_date: "2027-07-15".to_owned(),
            description: "Epoch fenced draft".to_owned(),
            intercompany: false,
            lines: vec![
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
            ],
        },
        state: SyncCommandState::LocalDraft,
        attempt_count: 0,
    }
}

#[test]
fn tc_sync_005_restore_epoch_bump_returns_resync_required_and_resyncs() {
    let company_id = CompanyId::new("0101234509");
    let actor = UserId(uuid_n(90));
    let device_id = "workstation-01";

    let store = InMemorySyncStore::new();
    store.seed_company_accounts(company_id, &["1111", "5111"]);
    let outbox = OutboxEngine::new(store.clone());
    let clock = FixedClock("2027-07-15T12:00:00Z");

    // Step 1: Sync initial draft cleanly at epoch 1 -> last_server_seq becomes 1.
    let cmd1_id = uuid_n(1001);
    let ent1_id = uuid_n(2001);
    outbox
        .enqueue_draft(draft_cmd(
            cmd1_id, company_id, device_id, actor, ent1_id, "100000",
        ))
        .expect("enqueue 1");
    outbox.mark_pending(cmd1_id).expect("pending 1");
    let batch1 = outbox
        .take_pending_batch(company_id, device_id, 10)
        .expect("take 1");
    let resp1 = InboxEngine::process_batch(&store, &clock, actor, batch1).expect("inbox 1");
    outbox
        .apply_batch_response(device_id, &resp1)
        .expect("apply 1");

    let cp1 = outbox
        .checkpoint(company_id, device_id)
        .expect("checkpoint 1");
    assert_eq!(cp1.known_epoch, 1);
    assert_eq!(cp1.last_server_seq, 1);

    // Step 2: Queue two more drafts: one becomes Uploading (cmd2), one stays PendingSync (cmd3).
    let cmd2_id = uuid_n(1002);
    let ent2_id = uuid_n(2002);
    let cmd3_id = uuid_n(1003);
    let ent3_id = uuid_n(2003);
    outbox
        .enqueue_draft(draft_cmd(
            cmd2_id, company_id, device_id, actor, ent2_id, "250000",
        ))
        .expect("enqueue 2");
    outbox.mark_pending(cmd2_id).expect("pending 2");
    let stale_batch = outbox
        .take_pending_batch(company_id, device_id, 1)
        .expect("take 2");
    assert_eq!(stale_batch.client_epoch, 1);
    assert_eq!(stale_batch.last_server_seq, 1);
    assert_eq!(stale_batch.commands.len(), 1);
    assert_eq!(stale_batch.commands[0].state, SyncCommandState::Uploading);

    outbox
        .enqueue_draft(draft_cmd(
            cmd3_id, company_id, device_id, actor, ent3_id, "350000",
        ))
        .expect("enqueue 3");
    outbox.mark_pending(cmd3_id).expect("pending 3");

    // Step 3: Server restores DB, bumping restore_epoch from 1 -> 2.
    let new_epoch = store.bump_restore_epoch(company_id);
    assert_eq!(new_epoch, 2);

    // Step 4: Stale batch hits InboxEngine -> ResyncRequired with ZERO server writes.
    let drafts_before = store.draft_count(company_id);
    let inbox_before = store.inbox_count(company_id);
    let audits_before = store.audit_logs(company_id).len();

    let resync_resp =
        InboxEngine::process_batch(&store, &clock, actor, stale_batch).expect("resync resp");
    assert!(matches!(
        resync_resp,
        SyncBatchResponse::ResyncRequired {
            company_id: cid,
            client_epoch: 1,
            server_epoch: 2,
            ..
        } if cid == company_id
    ));
    assert_eq!(store.draft_count(company_id), drafts_before);
    assert_eq!(store.inbox_count(company_id), inbox_before);
    assert_eq!(store.audit_logs(company_id).len(), audits_before);

    // Step 5: OutboxEngine applies ResyncRequired -> resets cursor and moves Uploading -> PendingSync at epoch 2.
    outbox
        .apply_batch_response(device_id, &resync_resp)
        .expect("apply resync");
    let cp2 = outbox
        .checkpoint(company_id, device_id)
        .expect("checkpoint 2");
    assert_eq!(cp2.known_epoch, 2);
    assert_eq!(cp2.last_server_seq, 0);

    let cmd2_after = store.get_command(cmd2_id).expect("get 2").expect("exists");
    let cmd3_after = store.get_command(cmd3_id).expect("get 3").expect("exists");
    assert_eq!(cmd2_after.state, SyncCommandState::PendingSync);
    assert_eq!(cmd2_after.client_epoch, 2);
    assert_eq!(cmd3_after.state, SyncCommandState::PendingSync);
    assert_eq!(cmd3_after.client_epoch, 2);

    // Step 6: Workstation retries cleanly at epoch 2 and server accepts both drafts.
    let retry_batch = outbox
        .take_pending_batch(company_id, device_id, 10)
        .expect("take retry");
    assert_eq!(retry_batch.client_epoch, 2);
    assert_eq!(retry_batch.last_server_seq, 0);
    assert_eq!(retry_batch.commands.len(), 2);

    let ok_resp = InboxEngine::process_batch(&store, &clock, actor, retry_batch).expect("retry ok");
    match &ok_resp {
        SyncBatchResponse::Applied {
            server_epoch,
            outcomes,
            ..
        } => {
            assert_eq!(*server_epoch, 2);
            assert_eq!(outcomes.len(), 2);
            assert!(matches!(outcomes[0], CommandOutcome::Accepted { .. }));
            assert!(matches!(outcomes[1], CommandOutcome::Accepted { .. }));
        }
        other => panic!("expected Applied, got {other:?}"),
    }
    outbox
        .apply_batch_response(device_id, &ok_resp)
        .expect("apply ok");

    assert_eq!(
        store.get_command(cmd2_id).expect("g2").expect("p2").state,
        SyncCommandState::Accepted
    );
    assert_eq!(
        store.get_command(cmd3_id).expect("g3").expect("p3").state,
        SyncCommandState::Accepted
    );
    assert_eq!(store.draft_count(company_id), 3);
}
