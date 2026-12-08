# `SPEC-SYNC-001`: Offline Command Sync (`Outbox`/`Inbox` & `restore_epoch`)

**Status:** `Approved` | **Module:** `SYNC` | **Phase:** `P8` | **Spec Due:** `08/05/2027`

---

## 1. Scope, Non-Scope & Traceability

- **In Scope:**
  - **Command-Based Outbox/Inbox Protocol (`ADR-0009` §2.5):** Offline workstation Outbox queuing voucher draft commands (`UpsertVoucherDraft`), server-side atomic Inbox ingestion (`SyncInboxUnitOfWork`), and full command state machine `LocalDraft -> PendingSync -> Uploading -> { Rejected | Conflict | Accepted } -> PostedCentrally -> Synchronized`.
  - **Idempotency (`POC-05`):** Replay-safe ingestion keyed by `(company_id, command_uuid)` so network retries never create duplicate drafts or duplicate audit entries.
  - **`Accepted != PostedCentrally` (`POC-06`):** Server Inbox ingestion only creates/updates unposted `DRAFT` vouchers (`voucher_number = NULL`); official GL posting remains strictly online under central RBAC, `Maker != Checker` SoD, and open-period checks.
  - **Optimistic Version & Central Lifecycle Conflict Detection (`POC-07`):** Explicit `expected_version` check per `(company_id, entity_id)` plus guard preventing offline drafts from overwriting centrally `POSTED` or `VOIDED` vouchers (no silent last-write-wins).
  - **Single-DB `restore_epoch` Fencing (`POC-12`, `SPEC-FND-004`):** Comparing `SyncBatchRequest.client_epoch` against `schema_metadata.restore_epoch`; any mismatch returns `SyncBatchResponse::ResyncRequired` immediately with zero server writes and resets the workstation checkpoint.
  - **Closed-Period Enforcement (`POC-13`) & Clock-Skew Immunity (`POC-17`):** Commands targeting closed accounting periods return `Rejected(PeriodClosed)`; `client_created_at_hint` is diagnostic only while all `created_at` and `audit_logs` timestamps use the server clock (`Clock`) and server-verified session `actor_id` (`ADR-0003`).
- **Out of Scope:**
  - Direct SQLite file synchronization or network-share (SMB/NFS) access (`AGENTS.md` §4.9 — strictly prohibited).
  - Online-only operations (`POST`/`VOID` GL & Cash vouchers, E-Invoice signing/CQT submission `SPEC-EINV-001`, period close/reopen, admin backup/restore).
  - Browser PWA local encrypted attachment chunked upload (`POC-08`, `POC-10`, `POC-18` — handled by frontend workstation shell and attachment endpoint).
- **BRD & Legal Sources (`TRACEABILITY.csv`):**
  - `BR-NFR-002..004`, `BR-NFR-006`, `BR-NFR-008..009`, `BR-NFR-012` (`docs/brd/14-module-nfr.md`).
  - Statutes: `Luật Kế toán 88/2015/QH13` (`Đ28`), `TT 99/2025/TT-BTC` (`Đ28`), `NĐ 356/2025/NĐ-CP`.
  - Architecture & POCs: [ADR-0003](../adr/0003-server-derived-identity.md), [ADR-0006](../adr/0006-sod-approval-threshold.md), [ADR-0009](../adr/0009-hybrid-architecture.md), [SPEC-FND-004](SPEC-FND-004.md), [SPEC-GL-001](SPEC-GL-001.md), [POC-PLAN.md](../architecture/POC-PLAN.md) (`POC-05..07`, `POC-12`, `POC-13`, `POC-17`).

---

## 2. Domain Model & Invariants (Zero I/O)

- **Protocol Models (`crates/sync/src/model.rs`):**
  - `SyncCommandState`: `LocalDraft | PendingSync | Uploading | Rejected | Conflict | Accepted | PostedCentrally | Synchronized`.
  - `OutboxCommand`: `{ command_uuid: Uuid, company_id: CompanyId, device_id: String, actor_id: UserId, entity_type: String, entity_id: Uuid, expected_version: i64, client_epoch: i64, client_created_at_hint: String, payload: SyncPayload, state: SyncCommandState, attempt_count: u32 }`.
  - `SyncVoucherLine`: Uses `domain::Money` (`Decimal` serialized as exact string), `account_code`, `currency_code`, `orig_amount`, `fx_rate`, `debit`, `credit`, `dim_dept`, `dim_project`, `branch_id`.
  - `SyncPayload::UpsertVoucherDraft { voucher_type, posting_date, description, intercompany, lines }`.
  - `SyncBatchRequest { company_id, device_id, client_epoch, last_server_seq, commands }`.
  - `CommandOutcome`: `Accepted { command_uuid, entity_id, server_version, server_seq, accepted_at } | Rejected { command_uuid, reason } | Conflict { command_uuid, conflict }`.
  - `SyncBatchResponse`: `ResyncRequired { company_id, client_epoch, server_epoch, reason } | Applied { company_id, server_epoch, new_server_seq, outcomes }`.
- **Invariants (`INV-SYNC-xx`):**
  - `INV-SYNC-01` *(ADR-0009 §2.5)*: `SyncCommandState` allows only valid forward/retry transitions (`LocalDraft -> PendingSync -> Uploading -> {Rejected | Conflict | Accepted}`, `Uploading -> PendingSync` on `ResyncRequired`, `Accepted -> PostedCentrally -> Synchronized`). Invalid jumps fail with `SyncError::InvalidStateTransition`.
  - `INV-SYNC-02` *(POC-05)*: `InboxEngine` checks `(company_id, command_uuid)` in `sync_inbox` before applying any side effects. Duplicate `command_uuid` returns the previously recorded `CommandOutcome` verbatim without creating duplicate drafts, bumping versions, or writing duplicate `audit_logs`.
  - `INV-SYNC-03` *(POC-06)*: `InboxEngine` only writes `DRAFT` vouchers (`status = 'DRAFT'`, `voucher_number = NULL`). It never transitions a voucher to `POSTED` and never allocates an official voucher sequence number.
  - `INV-SYNC-04` *(POC-07)*: Before upserting a draft, `InboxEngine` checks `vouchers.status` and `sync_draft_versions.version`. If the voucher is centrally `POSTED` or `VOIDED`, or if `current_version != cmd.expected_version`, it records `CommandOutcome::Conflict` with zero overwrite.
  - `INV-SYNC-05` *(POC-12, SPEC-FND-004)*: On every `process_batch`, `InboxEngine` reads `schema_metadata.restore_epoch`. If `req.client_epoch != server_epoch`, it returns `SyncBatchResponse::ResyncRequired` immediately without touching `sync_inbox`, `vouchers`, or `audit_logs`. On receiving `ResyncRequired`, `OutboxEngine` updates `known_epoch = server_epoch`, resets `last_server_seq = 0`, and moves `Uploading` commands back to `PendingSync` with the updated `client_epoch`.
  - `INV-SYNC-06` *(POC-13)*: Closed periods (`accounting_periods.is_closed == 1`) cannot accept offline drafts; `InboxEngine` records `Rejected(PeriodClosed { period })`.
  - `INV-SYNC-07` *(POC-17, ADR-0003)*: `InboxEngine` verifies `cmd.actor_id == session_actor` (rejecting spoofed actors with `Rejected(Forbidden)`) and `cmd.company_id == req.company_id` (`Rejected(TenantMismatch)`). Server timestamps (`accepted_at`, `created_at`, `audit_logs.created_at`) come exclusively from `Clock::now_rfc3339()`, ignoring `client_created_at_hint`.

---

## 3. State Machines

| Entity | State | Trigger | Next State | Guard(s) | Allowed Role(s) | Audit Event |
|---|---|---|---|---|---|---|
| **OutboxCommand** | `LocalDraft` | `mark_pending` | `PendingSync` | Valid payload | `JuniorDataEntry`, `ClientAccountant`, `ChiefAccountant` | *(client local)* |
| **OutboxCommand** | `PendingSync` | `take_pending_batch` | `Uploading` | `client_epoch == checkpoint.known_epoch` | Assigned user | *(client local)* |
| **OutboxCommand** | `Uploading` | `ResyncRequired` | `PendingSync` | Update `client_epoch = server_epoch`, reset `last_server_seq = 0` | Sync client | *(client local)* |
| **OutboxCommand** | `Uploading` | `apply_batch_response` | `Accepted` / `Rejected` / `Conflict` | Valid `CommandOutcome` for `command_uuid` | Sync server (`InboxEngine`) | `SYNC_ACCEPT_DRAFT` (on `Accepted`) |
| **OutboxCommand** | `Accepted` | `mark_posted_centrally` | `PostedCentrally` | Central GL `post_voucher` completed (`Maker != Checker`, open period) | `ChiefAccountant` (or `ClientAccountant < threshold`) | `POST_VOUCHER` |
| **OutboxCommand** | `PostedCentrally` | `mark_synchronized` | `Synchronized` | Central checkpoint confirmed | Sync client | *(client local)* |

---

## 4. Data Model & Persistence

- **Client DB (`{company_id}.db`) — `migrations/client/0006_sync_outbox_inbox.sql` (`schema_version = 6`):**
  - Update `trg_voucher_lines_no_delete`:
    `BEFORE DELETE ON voucher_lines WHEN EXISTS (SELECT 1 FROM vouchers WHERE id = OLD.voucher_id AND status != 'DRAFT') BEGIN SELECT RAISE(ABORT, 'voucher_lines are non-destructive'); END;`
    Preserves strict immutability for `POSTED` and `VOIDED` vouchers while permitting `upsert_synced_draft` to replace lines on `DRAFT` vouchers.
  - `sync_inbox (command_uuid TEXT NOT NULL, company_id TEXT NOT NULL, device_id TEXT NOT NULL, actor_id TEXT NOT NULL, entity_id TEXT NOT NULL, outcome_kind TEXT NOT NULL, outcome_json TEXT NOT NULL, server_seq INTEGER NOT NULL, created_at TEXT NOT NULL, PRIMARY KEY (company_id, command_uuid))`
  - `sync_draft_versions (company_id TEXT NOT NULL, entity_id TEXT NOT NULL, version INTEGER NOT NULL, PRIMARY KEY (company_id, entity_id))`
- **Workstation Local DB (and `0006` schema definition):**
  - `sync_outbox (command_uuid TEXT PRIMARY KEY, company_id TEXT NOT NULL, device_id TEXT NOT NULL, state TEXT NOT NULL, client_epoch INTEGER NOT NULL, attempt_count INTEGER NOT NULL DEFAULT 0, payload_json TEXT NOT NULL, updated_at TEXT NOT NULL)`
  - `sync_checkpoints (company_id TEXT NOT NULL, device_id TEXT NOT NULL, known_epoch INTEGER NOT NULL DEFAULT 1, last_server_seq INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (company_id, device_id))`

---

## 5. Operations & API

| Operation | Input | Validation Order | Outcome / Error Mapping | Auth & SoD | Idempotency | Offline-Sync Behavior |
|---|---|---|---|---|---|---|
| `OutboxEngine::enqueue_draft` | `OutboxCommand` (`LocalDraft`) | Validate non-empty `device_id`, `entity_type` | `SyncError::Storage` / `InvalidPayload` | Local authenticated user | Keyed by `command_uuid` | Client-local |
| `OutboxEngine::take_pending_batch` | `company_id, device_id, limit` | Read checkpoint `(known_epoch, last_server_seq)` -> transition `PendingSync -> Uploading` (also retries `Uploading`) | `SyncError::Storage` | Local authenticated user | Same `command_uuid` reused on retry | Client-local |
| `OutboxEngine::apply_batch_response` | `SyncBatchResponse` | If `ResyncRequired`: update `known_epoch`, reset `last_server_seq = 0`, revert `Uploading -> PendingSync`; if `Applied`: apply outcomes + update `last_server_seq` | `SyncError::InvalidStateTransition` / `Storage` | Server-verified response | Idempotent outcome application | Resyncs on epoch bump |
| `InboxEngine::process_batch` | `session_actor, SyncBatchRequest` | Inside `BEGIN IMMEDIATE`: 1. Check `restore_epoch` (`ResyncRequired` if mismatch) -> 2. Per command: tenant check -> `actor_id == session_actor` -> `find_inbox_outcome` (`POC-05`) -> double-entry + FX + COA -> period open (`POC-13`) -> central status & `expected_version` (`POC-07`) -> upsert `DRAFT` + `audit_logs` (`SYNC_ACCEPT_DRAFT`) | `SyncBatchResponse::ResyncRequired` or `Applied` (`Accepted` / `Rejected` / `Conflict`) | `session_actor` from server session; GL posting still requires central `ChiefAccountant`/SoD | Keyed by `(company_id, command_uuid)` | Core Mode B sync gate |

---

## 6. Calculations & Worked Examples

1. **Idempotent Retry (`POC-05`):**
   - Workstation queues `command_uuid = C1` (`expected_version = 0`, `entity_id = V1`) and sends `SyncBatchRequest`. Server commits `Accepted { server_version: 1, server_seq: 1 }` in `sync_inbox`, creates `V1` (`DRAFT`, `version = 1`), and writes 1 `SYNC_ACCEPT_DRAFT` audit row. Network drops before client receives response. Client retries `take_inflight_or_pending` with the exact same `C1`. Server finds `C1` in `sync_inbox` and returns the exact stored `Accepted` outcome without touching `vouchers`, `sync_draft_versions`, or `audit_logs`.
2. **Optimistic Version Conflict (`POC-07`):**
   - Devices `D1` and `D2` both read draft `V1` at `version = 1`. `D1` syncs edit `C2` (`expected_version = 1`) -> `Accepted` (`server_version = 2`). `D2` syncs edit `C3` (`expected_version = 1`) -> `Conflict { entity_id: V1, expected_version: 1, actual_version: 2 }`. `D1`'s draft `V1` (`version = 2`) is untouched.
3. **Single-DB Restore Epoch Fence (`POC-12`):**
   - Workstation checkpoint has `known_epoch = 1`, `last_server_seq = 42`. Server restores `{company_id}.db`, bumping `schema_metadata.restore_epoch` to `2`. Workstation sends batch with `client_epoch = 1`. Server immediately returns `ResyncRequired { client_epoch: 1, server_epoch: 2 }`. `OutboxEngine` sets `known_epoch = 2`, `last_server_seq = 0`, moves `Uploading` commands to `PendingSync` with `client_epoch = 2`, and retries cleanly.

---

## 7. Test Plan (`TC-SYNC-nnn`)

| Test ID | Kind | Verifies | Scenario & Expected Result |
|---|---|---|---|
| `TC-SYNC-001` | `unit` | `INV-SYNC-01` | Full transition chain `LocalDraft -> PendingSync -> Uploading -> Accepted -> PostedCentrally -> Synchronized` succeeds; illegal jumps (e.g. `LocalDraft -> PostedCentrally`, `Accepted -> LocalDraft`) fail with `InvalidStateTransition`. |
| `TC-SYNC-002` | `sync` | `INV-SYNC-02`, `POC-05` | Replaying identical `SyncBatchRequest` 5× produces 1 `DRAFT` voucher, 1 `sync_inbox` row, and 1 `audit_logs` row. |
| `TC-SYNC-003` | `sync` | `INV-SYNC-03`, `POC-06` | `InboxEngine` accepts valid draft (`Accepted`), leaving `vouchers.status = 'DRAFT'`, `voucher_number = NULL`, and `posted_count = 0`. |
| `TC-SYNC-004` | `sync` | `INV-SYNC-04`, `POC-07` | Concurrent offline edits with `expected_version = 1`: 1st succeeds (`version = 2`), 2nd returns `Conflict(expected=1, actual=2)`; editing a centrally `POSTED` or `VOIDED` voucher returns `Conflict`. |
| `TC-SYNC-005` | `sync` | `INV-SYNC-05`, `POC-12` | Real SQLite `restore_epoch` bump (`1 -> 2`) causes `SyncBatchResponse::ResyncRequired`, zero server writes, and `OutboxEngine` resets `last_server_seq = 0` + `known_epoch = 2`. |
| `TC-SYNC-006` | `sync` | `INV-SYNC-06`, `POC-13` | Offline draft targeting closed period `2027-07` returns `Rejected(PeriodClosed)` with zero draft rows written. |
| `TC-SYNC-007` | `sync` | `INV-SYNC-07`, `POC-17` | Workstation `client_created_at_hint` skewed `-48h`/`+48h` is ignored; `audit_logs.created_at` and `vouchers.created_at` use server `Clock`; mismatched `actor_id` returns `Rejected(Forbidden)`. |
| `TC-SYNC-008` | `int` | `SPEC-SYNC-001` §4 | Updating `DRAFT` voucher lines succeeds under `0006` `trg_voucher_lines_no_delete`, while `DELETE` on `POSTED` `voucher_lines` still aborts. |
| `TC-SYNC-009` | `int` | `SPEC-SYNC-001` §4 | `SqliteOutboxStore` persists `sync_outbox` and `sync_checkpoints` durably across store re-open on local SQLite file. |
| `TC-SYNC-010` | `iso` | `INV-SYNC-07`, `POC-03` | Command inside batch with mismatched `company_id` returns `Rejected(TenantMismatch)` with zero cross-tenant writes. |

---

## 8. NFR Impact

- **Audit:** Every accepted draft writes `SYNC_ACCEPT_DRAFT` into `audit_logs` inside the same `BEGIN IMMEDIATE` transaction using server `Clock` and session `actor_id`.
- **Reliability & Durability:** `SqliteSyncInboxUow` uses `WriterActor::write_immediate` (`WAL`, `synchronous = FULL`, `foreign_keys = ON`); `SqliteOutboxStore` persists client state durably in SQLite without network shares.
- **Security:** `actor_id` is verified against the authenticated server session; `company_id` is enforced on every table and query.

---

## 9. Open Questions & Acceptance Checklist

- **Open Questions:**
  1. **Owner Decisions `#6–#8` (Offline Duration, PWA vs Tauri, Multi-User Offline):** Provisional defaults from [OWNER_DECISIONS.md](../OWNER_DECISIONS.md) (`1–3 days`, PWA drafts only, concurrent offline drafts with optimistic `version` conflict) are implemented in `SPEC-SYNC-001`; switching PWA to Tauri 2 requires no change to `crates/sync` command contracts.
- **Definition of Done ("Spec Approved" Gate):**
  - [x] `POC-05..07`, `POC-12`, `POC-13`, `POC-17` covered by `TC-SYNC-001..010`.
  - [x] `ADR-0009` §2.5 state machine and `restore_epoch` fencing specified end-to-end.
  - [x] Reviewed & signed off (`Approved` for `crates/sync` + `store-sqlite` sync persistence).
