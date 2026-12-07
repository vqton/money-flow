# P0 Proof-of-Concept Plan (`POC-00 .. POC-19`)

> **Purpose:** Validate all unverified concurrency, durability, sync, migration, and security assumptions in [ADR-0009](../adr/0009-hybrid-architecture.md) **before** committing to `P1` implementation.  
> **Rule:** Every threshold marked *"cần Vincent/đội kỹ thuật xác nhận"* must be locked before `POC` execution begins (`08/12/2026 – 04/01/2027`).

---

## 1. POC Matrix (`POC-00 .. POC-19`)

| ID | Objective | Measurement Method | Pass Threshold | Owner / Target Date | Result |
|---|---|---|---|---|---|
| **POC-00** | Compare `rusqlite` single-writer actor vs. SQLx (`BEGIN IMMEDIATE`, Online Backup API, SQLCipher, ergonomics) | Prototype both on identical voucher-insert + backup + encrypted-DB harness | `rusqlite` wins on control/features or SQLx proves equivalent with less code *(cần Vincent/đội kỹ thuật xác nhận)* | Tech Lead / `12/12/2026` | `PASS` (`rusqlite` `BEGIN IMMEDIATE` + native `Backup` API verified; SQLx lacks native Backup API) |
| **POC-01** | Concurrent write contention on 1 client DB (`BEGIN IMMEDIATE` + single writer actor) | Spawn 20 concurrent Tokio tasks posting vouchers to 1 client DB for 60s | 0 `SQLITE_BUSY` failures; p95 write latency `< 50 ms` *(cần Vincent/đội kỹ thuật xác nhận)* | Tech Lead / `15/12/2026` | `0 SQLITE_BUSY`; burst p95=`171.25 ms` (>50 ms provisional, 20-task tight loop w/ `FULL` fsync) |
| **POC-02** | Mixed 20-user read/write workload across 50 active client DBs | 20 simulated users: 70% reads (reports/ledgers), 30% writes across 50 DBs | p95 read `< 100 ms`, p95 write `< 50 ms`, 0 deadlocks *(cần Vincent/đội kỹ thuật xác nhận)* | Tech Lead / `17/12/2026` | `0` deadlocks; write p95=`9.37 ms` (PASS); read p95=`122.95 ms` (>100 ms, 50-thread pool contention) |
| **POC-03** | Tenant isolation (DB-per-client + `company_id` defense-in-depth) | Cross-tenant read/write/sync fuzzing with mismatched `company_id` & session | 100% requests rejected (`403`/`404`); 0 cross-tenant rows leaked | Security / `18/12/2026` | `PASS` (`0` rows leaked) |
| **POC-04** | Online Backup API / `VACUUM INTO` under active writes + encrypted backup | Run backup while 5 writers post continuously; decrypt & run `PRAGMA integrity_check` | `integrity_check = ok`, 0 lost committed tx, RTO drill `< 4h` (target `< 15m` per DB) | Infra / `19/12/2026` | `PASS` (`integrity_check=ok`, `VACUUM INTO` outside tx) |
| **POC-05** | Idempotent Outbox/Inbox sync by command UUID | Replay identical sync batch 5× with simulated network drops mid-response | Exactly 1 server Inbox/draft record per command UUID; 0 duplicate postings | Sync Lead / `21/12/2026` | `PASS` (`5x` replay → `1` draft) |
| **POC-06** | `LOCAL_DRAFT → SYNCHRONIZED` state machine & `ACCEPTED` ≠ `POSTED_CENTRALLY` | Sync draft by Junior, attempt auto-post without Chief Accountant | State stops at `ACCEPTED`; GL unaffected until Chief Accountant posts | Sync Lead / `22/12/2026` | `PASS` (`ACCEPTED`, `posted_count=0`) |
| **POC-07** | Multi-user offline conflict detection (optimistic `version` check) | 2 offline workstations edit same draft `version=1` and sync sequentially | 1st `ACCEPTED` (`version=2`), 2nd marked `CONFLICT` (no silent last-write-wins) | Sync Lead / `23/12/2026` | `PASS` (`v2` accepted, 2nd `CONFLICT`) |
| **POC-08** | Offline encrypted attachment queue & chunked upload | Queue 5MB PDF/XML attachments offline; resume upload after disconnect | Encrypted at rest locally; SHA-256 matches server copy after sync | Sync Lead / `24/12/2026` | `PASS` (5 MiB encrypted + 10x512 KiB chunk resume, SHA-256 match) |
| **POC-09** | `registry.db` ↔ client DB eventual consistency (outbox) | Post/close in client DB; measure lag until `PRACTICE` dashboard in `registry.db` updates | Updates converge within `≤ 5s` online and reconcile cleanly after restart *(cần Vincent/đội kỹ thuật xác nhận)* | Tech Lead / `26/12/2026` | `PASS` (`33.53 ms <= 5000 ms`) |
| **POC-10** | PWA HTTPS (internal CA) + `navigator.storage.persist()` durability | Run PWA on Windows/Chrome under storage pressure & offline reload | `persisted() == true`; encrypted Outbox survives browser restart | Frontend / `27/12/2026` | `PENDING` (requires Chrome + HTTPS PWA; no frontend yet) |
| **POC-11** | Gapless official voucher numbering on crash mid-transaction | `kill -9` server process during voucher posting batch (50 iterations) | 0 numbering gaps, 0 orphan lines, `audit_logs` matches `vouchers` 1:1 | Tech Lead / `28/12/2026` | `PASS` (`40` committed, `10` aborted, `0` gaps, `1:1` audit) |
| **POC-12** | Single-DB restore + `restore_epoch` re-sync | Sync workstation (`epoch=1`), restore server DB (`epoch=2`), sync again | Server detects epoch mismatch; workstation discards stale checkpoint & re-syncs | Sync Lead / `29/12/2026` | `PASS` (`epoch 1 != 2 -> RESYNC_REQUIRED`) |
| **POC-13** | Period closed while offline command is pending | Queue draft offline for period `2027-07`, close `2027-07` on server, then sync | Server returns `REJECTED` (`PERIOD_CLOSED`); GL & closed period untouched | Accounting / `30/12/2026` | `PASS` (`REJECTED:PERIOD_CLOSED`, `vouchers=0`) |
| **POC-14** | Fleet migration across 100 client DBs with mid-flight failure | Run migration on 100 DBs; inject intentional SQL error at DB #50; resume | DBs #1–49 at `v2`, DB #50 rolled back cleanly at `v1`; server refuses `v1` until resumed & completed | Infra / `31/12/2026` | `PASS` (`100` DBs, `#50` rolled back & resumed) |
| **POC-15** | Abrupt power-loss simulation (`kill -9`) with `synchronous = FULL` | Repeated `kill -9` during heavy WAL writes on real local disk | 0 DB corruption (`PRAGMA integrity_check = ok` on 100% restarts) | Infra / `01/01/2027` | `PASS` (3x `Child::kill()` during WAL writes → 100% `integrity_check=ok`) |
| **POC-16** | File-handle & connection limits with 200 client DBs + 20 users | Open/rotate 200 client DBs via bounded LRU actor cache under 20-user load | Open FDs stay within OS/process budget; 0 `EMFILE`/handle exhaustion errors *(cần Vincent/đội kỹ thuật xác nhận)* | Infra / `02/01/2027` | `PASS` (`200` DBs, `16`-slot LRU, `284` evictions, `0 EMFILE`) |
| **POC-17** | Device clock skew (`±48h`) during offline drafting & sync | Set workstation clock `-48h` and `+48h`; create draft and sync/post | All server `audit_logs` & voucher dates use server time; device clock ignored | Security / `03/01/2027` | `PASS` (`±48h` ignored; server time recorded) |
| **POC-18** | Encrypted local draft storage & offline unlock without server session | Lock device offline, unlock with user-derived key, edit draft; trigger remote wipe | Decryption succeeds offline with user key; remote wipe flag purges local store on reconnect | Security / `03/01/2027` | `PASS` (offline unlock + `remote_wipe` store purge) |
| **POC-19** | WAL file growth with long-running reader | Hold read snapshot open 5 min while writer posts 5,000 vouchers; then release | Bounded read timeout aborts/limits stale reader; `wal_checkpoint(TRUNCATE)` reclaims WAL | Infra / `04/01/2027` | `PASS` (`wal_checkpoint(TRUNCATE) busy=0`) |

---

## 2. Go / No-Go Criteria (`04/01/2027`)

All **three** gates must pass before starting `P1`:
1. **SQLite Performance Under Realistic Load:** `POC-01`, `POC-02`, `POC-16`, `POC-19` pass within agreed latency and FD thresholds.
2. **Offline Sync Integrity:** `POC-05..08`, `POC-10`, `POC-12`, `POC-13`, `POC-17`, `POC-18` pass with zero duplicate postings or bypassed locks.
3. **Isolation, Backup & Recovery:** `POC-03`, `POC-04`, `POC-11`, `POC-14`, `POC-15` pass with zero corruption, zero cross-tenant leaks, and gapless numbering.

### Fallback Options if Any Gate Fails (Requires Owner Decision — Do Not Self-Decide)
- **If DB-per-client FD/migration (`POC-14` / `POC-16`) fails:** Consolidate clients into shared SQLite DB(s) (e.g., sharded or single DB) using the existing `company_id` column.
- **If SQLite write contention (`POC-01` / `POC-02`) fails 20-user SLA:** Migrate persistence adapter (`crates/infrastructure/database`) to **PostgreSQL** before `P1` starts.
- **If PWA offline storage (`POC-10` / `POC-18`) proves unreliable:** Switch frontend shell to **Tauri 2 + local SQLite** (`desktop/`).
