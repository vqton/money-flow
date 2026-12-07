# `SPEC-FND-001`: Registry & Client DB Lifecycle

**Status:** `Approved` | **Module:** `FND` (`store-sqlite` / `app`) | **Phase:** `P1` | **Spec Due:** `29/12/2026`

> Every section `1–9` is mandatory (`N/A — <reason>` allowed when genuinely inapplicable).

## 1. Scope, Non-Scope & Traceability
- **In Scope:**
  - Central **`registry.db`** lifecycle (company catalog, DB path routing, migration version tracking).
  - Per-client **`{company_id}.db`** isolation (`CLIENT_DB_DIR/{company_id}.db`) + mandatory `company_id` column defense-in-depth.
  - **Bounded LRU Actor & Reader Pool** (`POC-16`): per-DB single `WriterActor` (`BEGIN IMMEDIATE`, `mpsc`) + pooled `SQLITE_OPEN_READ_ONLY` readers (`POC-02`), capping open FDs on Windows/Linux.
  - **Connection PRAGMAs & Non-Transactional Maintenance:** `WAL`, `synchronous = FULL`, `foreign_keys = ON`, `busy_timeout = 5000`; `VACUUM INTO` / `wal_checkpoint(TRUNCATE)` outside `BEGIN IMMEDIATE` (`POC-04`, `POC-19`).
  - **Fleet Migrator (`POC-14`):** Embedded SHA-256 checksummed migrations across `registry.db` + all active `{company_id}.db` files, atomic per-DB rollback, refuse startup on version/checksum mismatch.
- **Out of Scope:**
  - User authentication, Argon2id, and server session tokens (`SPEC-FND-002`).
  - Audit log triggers and business event schema (`SPEC-FND-003`).
  - Encrypted archive export/restore drills (`SPEC-FND-004`).
  - Accounting tables (GL/AP/AR/INV/FA/TAX — `SPEC-GL-001`+).
- **BRD & Legal Sources (`TRACEABILITY.csv`):**
  - `BR-NFR-001..004`, `BR-NFR-008..009`, `BR-NFR-015..016` (`docs/brd/14-module-nfr.md`), `BR-PRAC-001` (`docs/brd/12-module-practice.md`).
  - Architecture & ADRs: [AGENTS.md](../../AGENTS.md) §4.6–4.9, [ADR-0009](../adr/0009-hybrid-architecture.md), [ADR-0010](../adr/0010-workspace-layering-and-crate-boundaries.md).
  - P0 Empirical Evidence: [POC-PLAN.md](../architecture/POC-PLAN.md) (`POC-00..02`, `POC-04`, `POC-14..16`, `POC-19`).

## 2. Domain Model & Invariants (Zero I/O)
- **Entities & Value Objects:** `CompanyId` (`Uuid`), `DbHandleKey`, `SchemaVersion` (`i64`), `MigrationChecksum` (64-char lowercase hex SHA-256), `DbLifecycleState` (`Provisioning | Active | Suspended | Archived`), `StorageError` (`ChecksumMismatch`, `TenantNotFound`, `WriterClosed`, `DatabaseBusy`).
- **Invariants (`INV-xx`):**
  - `INV-FND-01` *(AGENTS.md §4.6, ADR-0009)*: Every tenant company maps 1:1 to `{CLIENT_DB_DIR}/{company_id}.db` via canonical `CompanyId` (UUID); path traversal (`..`, slashes) is impossible because filenames are derived solely from parsed `Uuid`.
  - `INV-FND-02` *(AGENTS.md §4.7)*: At most one `WriterActor` exists per `{company_id}.db` at any moment; all write transactions use `BEGIN IMMEDIATE`; `Drop` closes channel and joins worker thread cleanly.
  - `INV-FND-03` *(POC-04, POC-19)*: `VACUUM INTO` and `PRAGMA wal_checkpoint(TRUNCATE)` never execute inside an active `BEGIN IMMEDIATE` transaction.
  - `INV-FND-04` *(POC-16)*: Active `(WriterActor, ReadConnection)` pairs in memory are bounded by a configurable `MAX_OPEN_CLIENT_DBS` LRU capacity (default `16`–`32`), evicting least-recently-used handles cleanly before opening new ones.
  - `INV-FND-05` *(POC-14)*: Every migration is embedded, monotonically versioned, and SHA-256 checksummed; mismatch on any already-applied version halts startup (`ChecksumMismatch`), and partial fleet failure leaves unmigrated DBs at `v(n-1)` and blocks serving stale DBs.
  - `INV-FND-06` *(AGENTS.md §4.9)*: Placing SQLite DB files on network shares (SMB/NFS/UNC paths) is rejected at startup validation.

## 3. State Machines
| Entity | State | Trigger | Next State | Guard(s) | Allowed Role(s) | Audit Event |
|---|---|---|---|---|---|---|
| **ClientDb** | *(none)* | `provision_client_db` | `Active` | Valid `CompanyId`, local disk path, `CLIENT_MIGRATIONS` pass | `SystemAdmin` | `CLIENT_DB_PROVISIONED` |
| **ClientDb** | `Active` | `suspend_client` | `Suspended` | No active write in flight; evict from LRU pool | `SystemAdmin` | `CLIENT_DB_SUSPENDED` |
| **ClientDb** | `Active` | `archive_client` | `Archived` | Final backup + `integrity_check=ok` | `SystemAdmin` | `CLIENT_DB_ARCHIVED` |
| **FleetMigration** | `Pending` | `run_fleet_migrations` | `Applied` | Checksum matches prior versions; `BEGIN IMMEDIATE` succeeds per DB | `System` (`apps/tools` / startup) | `FLEET_MIGRATION_APPLIED` |

## 4. Data Model & Persistence
- **DB Placement:** `registry.db` holds tenant catalog & migration status; `{company_id}.db` holds `schema_version` and `schema_metadata` (`restore_epoch`).
- **Tables / Columns / Types:**
  - `registry.db`:
    - `schema_version (version INTEGER PRIMARY KEY NOT NULL, name TEXT NOT NULL, checksum TEXT NOT NULL, applied_at TEXT NOT NULL)`
    - `companies (id TEXT PRIMARY KEY NOT NULL, code TEXT NOT NULL UNIQUE, name TEXT NOT NULL, db_filename TEXT NOT NULL UNIQUE, status TEXT NOT NULL, schema_version INTEGER NOT NULL, created_at TEXT NOT NULL)`
  - `{company_id}.db`:
    - `schema_version (version INTEGER PRIMARY KEY NOT NULL, name TEXT NOT NULL, checksum TEXT NOT NULL, applied_at TEXT NOT NULL)`
    - `schema_metadata (id INTEGER PRIMARY KEY CHECK (id = 1), company_id TEXT NOT NULL, restore_epoch INTEGER NOT NULL DEFAULT 1)`
- **Migration Notes:** `migrations/registry/` and `migrations/client/` embedded via `include_str!`; each migration runs inside `TransactionBehavior::Immediate`; `PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;` applied on every opened connection (`connection::configure_connection`).

## 5. Operations & API
| Op / Endpoint | Input | Validation Order | Error Mapping (`StoreError` / `ApiError`) | Auth & SoD (`Role`, `Maker != Checker`) | Idempotency | Offline-Sync Behavior |
|---|---|---|---|---|---|---|
| `ClientPool::writer(company_id)` | `CompanyId` | Check `registry.db` active status → LRU lookup/open → verify `schema_version` | `TenantNotFound→404`, `WriterClosed→500` | Server-verified session + tenant assignment | Idempotent handle fetch | Online server op |
| `ClientPool::reader(company_id)` | `CompanyId` | Check active status → LRU pooled `SQLITE_OPEN_READ_ONLY` | `TenantNotFound→404` | Server-verified session + tenant assignment | Read-only | Online server op |
| `tools migrate --all` | CLI flags (`--dry-run`) | Validate non-UNC local path → migrate `registry.db` → migrate all `companies` | `ChecksumMismatch→exit(1)`, `Sqlite→exit(1)` | Local admin CLI | Resumable; skips applied matching checksums | Offline/maintenance CLI |
| `tools integrity-check` | `--company-id` / `--all` | Open non-tx connection → `PRAGMA integrity_check` | Non-`"ok"` → `exit(1)` | Local admin CLI | Read-only | Maintenance CLI |

## 6. Calculations & Worked Examples
- **LRU Handle Budget (`POC-16`):** Each active client slot holds `1` write connection (`1` DB + WAL + SHM = `3` handles) + `1` read-only connection (`~1`–`3` handles) ≈ `6` OS handles per active slot. Capping `MAX_OPEN_CLIENT_DBS = 32` bounds open handles to `~192` regardless of whether `200` or `1,000` client companies exist on disk (`0 EMFILE`).
- **SHA-256 Migration Verification:** `sha256_hex(sql)` computes 64 lowercase hex characters; `0001_init.sql` edited after application triggers immediate `ChecksumMismatch` before executing any DDL.

## 7. Test Plan (`TC-FND-nnn`)
| Test ID | Kind | Verifies | Scenario & Expected Result |
|---|---|---|---|
| `TC-FND-001` | `unit` | `INV-FND-01`, `INV-FND-06` | Path builder rejects non-UUID strings; UNC/network paths (`\\server\share`) rejected at startup. |
| `TC-FND-002` | `int` | `INV-FND-02`, `POC-01` | 20 concurrent tasks write to 1 DB via `WriterActor` (`BEGIN IMMEDIATE`) with `0` `SQLITE_BUSY` errors; `Drop` joins cleanly. |
| `TC-FND-003` | `int` | `INV-FND-03`, `POC-04`, `POC-19` | `VACUUM INTO` and `wal_checkpoint(TRUNCATE)` run on non-tx connection while writer is active (`integrity_check = ok`, `busy = 0`). |
| `TC-FND-004` | `int` | `INV-FND-04`, `POC-16` | Rotating 200 client DBs through `ClientPool(cap=16)` triggers LRU eviction cleanly with `active <= 16` and `0 EMFILE`. |
| `TC-FND-005` | `int` | `INV-FND-05`, `POC-14` | Fleet migration across 100 DBs with injected error at #50 rolls back #50 to `v1`, refuses stale serving, and resumes #50–100 to `v2`. |
| `TC-FND-006` | `crash` | `POC-15` | Abrupt `Child::kill()` during WAL `synchronous=FULL` writes yields `100%` `PRAGMA integrity_check = ok` on restart. |

## 8. NFR Impact
- **Audit:** Provisioning, suspension, archiving, and schema migration events emit `audit_logs` records (integrated with `SPEC-FND-003`).
- **Security & Isolation:** Parameterized SQL only; DB-per-client + `company_id` column; UNC network paths banned.
- **Performance & Memory (8 GB Windows Host):** Bounded LRU pool (`MAX_OPEN_CLIENT_DBS`) prevents unbounded thread/FD growth (`POC-02` proved unpooled `50` actor threads + `spawn_blocking` degrades read p95 on 4-core i5; pooled/bounded actors keep FD & thread count predictable).

## 9. Open Questions & Acceptance Checklist
- **Open Questions:**
  1. **Owner Decision `#5` (Windows-first OS):** Confirmed in chat (`2026-12-07`); awaiting Vincent's `[x]` commit in [OWNER_DECISIONS.md](../OWNER_DECISIONS.md).
  2. **P0 Latency Thresholds (`POC-01` / `POC-02`):** Confirm final SLA wording (`POC-01` 20-task burst `171.25 ms` vs single-tx `< 50 ms`; `POC-02` bounded pool read p95 target) before `P1` starts.
- **Definition of Done ("Spec Approved" Gate):**
  - [x] `POC-00`, `POC-01`, `POC-02`, `POC-04`, `POC-14`, `POC-15`, `POC-16`, `POC-19` executed & recorded in `POC-PLAN.md`.
  - [ ] All `INV-FND-01..06` mapped to `TC-FND-001..006` and reviewed.
  - [ ] Vincent confirms `#5` in `OWNER_DECISIONS.md` and signs off `Draft → Approved`.
