# `SPEC-FND-004`: Backup, Encrypted Archives & `restore_epoch`

**Status:** `Approved` | **Module:** `FND` (`store-sqlite` / `apps/tools` / `api`) | **Phase:** `P1` | **Spec Due:** `29/12/2026`

> Every section `1–9` is mandatory (`N/A — <reason>` allowed when genuinely inapplicable).

## 1. Scope, Non-Scope & Traceability
- **In Scope:**
  - Consistent online SQLite backups via **`VACUUM INTO`** and **`rusqlite::backup::Backup`** (`POC-00`, `POC-04`) executed **outside** `BEGIN IMMEDIATE` transactions (`AGENTS.md` §4.7).
  - **Encrypted Archive Format:** Authenticated AEAD encryption (`ENCRYPTION_KEY_PATH` master key) + SHA-256 manifest verification (`RPO 24h`, `RTO < 4h`, target `< 15m` per DB).
  - **Restore & `restore_epoch` (`POC-12`):** Restoring a client DB bumps `schema_metadata.restore_epoch` (`epoch + 1`), forcing offline sync clients to discard stale cursors and re-sync cleanly.
  - **Verification Gate:** Mandatory `PRAGMA integrity_check = ok` on every backup & restore before accepting traffic.
- **Out of Scope:**
  - Offline workstation attachment chunked upload (`SPEC-SYNC-001`, `POC-08`).
  - Off-site cloud/S3 replication policies (ops/deployment).
- **BRD & Legal Sources (`TRACEABILITY.csv`):**
  - `BR-NFR-005..006`, `BR-NFR-015..016` (`docs/brd/14-module-nfr.md`).
  - Statutes: `Luật An ninh mạng 116/2025/QH15`, `NĐ 356/2025/NĐ-CP` (bảo vệ dữ liệu cá nhân), `TT 99/2025/TT-BTC` (`Đ28`).
  - ADRs & POCs: [AGENTS.md](../../AGENTS.md) §4.7 & §4.9, [ADR-0009](../adr/0009-hybrid-architecture.md), [POC-PLAN.md](../architecture/POC-PLAN.md) (`POC-00`, `POC-04`, `POC-12`, `POC-15`).

## 2. Domain Model & Invariants (Zero I/O)
- **Entities & Value Objects:** `BackupManifest { backup_id, company_id, schema_version, restore_epoch, sha256_plain, created_at }`, `RestoreEpoch` (`u64` monotonic >= 1), `BackupError` (`EncryptionFailed`, `IntegrityCheckFailed`, `InvalidMasterKey`, `TargetBusy`).
- **Invariants (`INV-xx`):**
  - `INV-FND-16` *(AGENTS.md §4.7, POC-04)*: Backups **never** copy open `.db`/`.db-wal` files with `fs::copy`; only `VACUUM INTO` or SQLite Online Backup API on a non-transactional connection is permitted.
  - `INV-FND-17` *(POC-04)*: Every backup artifact is verified with `PRAGMA integrity_check = ok` before encryption, and every restore verifies `integrity_check = ok` before swapping into `CLIENT_DB_DIR`.
  - `INV-FND-18` *(POC-12)*: Every successful restore of `{company_id}.db` increments `schema_metadata.restore_epoch` atomically (`restore_epoch = restore_epoch + 1`) and evicts any cached `WriterActor`/reader in `ClientPool`.
  - `INV-FND-19` *(AGENTS.md §5)*: Master key at `ENCRYPTION_KEY_PATH` is never logged, serialized into `BackupManifest`, or committed to VCS.

## 3. State Machines
| Entity | State | Trigger | Next State | Guard(s) | Allowed Role(s) | Audit Event |
|---|---|---|---|---|---|---|
| **BackupJob** | `Pending` | `run_backup` | `VerifiedEncrypted` | Non-tx `VACUUM INTO`, `integrity_check=ok`, AEAD encrypt | `SystemAdmin` / CLI | `BACKUP` |
| **ClientDb** | `Active` | `restore_backup` | `Active (epoch+1)` | Decrypt + `integrity_check=ok`, evict `ClientPool`, bump `restore_epoch` | `SystemAdmin` / CLI | `RESTORE_COMPLETED` |

## 4. Data Model & Persistence
- **DB Placement:**
  - `registry.db`: `backup_history (id TEXT PRIMARY KEY, company_id TEXT, filename TEXT NOT NULL, sha256 TEXT NOT NULL, restore_epoch INTEGER NOT NULL, created_at TEXT NOT NULL, actor TEXT NOT NULL)`.
  - `{company_id}.db`: `schema_metadata (id INTEGER PRIMARY KEY CHECK (id = 1), company_id TEXT NOT NULL, restore_epoch INTEGER NOT NULL DEFAULT 1)` (defined in `SPEC-FND-001`).
- **Migration Notes:** `backup_history` added in `migrations/registry/0004_backup_history.sql`; `VACUUM INTO` writes to a staging temp file in `BACKUP_DIR` before encryption.

## 5. Operations & API
| Op / Endpoint | Input | Validation Order | Error Mapping (`ApiError`) | Auth & SoD | Idempotency | Offline-Sync Behavior |
|---|---|---|---|---|---|---|
| `POST /api/v1/admin/backups` | `company_id` (optional = all) | Session → `RequireSystemAdmin` → non-tx `VACUUM INTO` → `integrity_check` → encrypt → audit | `Forbidden→403`, `NotFound→404`, `Internal→500` | `SystemAdmin` only; `actor` from session | New timestamped archive | Online-only |
| `tools backup --all` | `--out-dir` | Validate `ENCRYPTION_KEY_PATH` → backup `registry.db` + all client DBs | Non-zero exit on `integrity_check != ok` | Local admin CLI | Timestamped output | Maintenance CLI |
| `tools restore --company-id <id> --file <enc>` | `company_id, file` | Decrypt → `integrity_check=ok` → atomic swap → `restore_epoch + 1` | Non-zero exit on decrypt/integrity fail | Local admin CLI (server stopped or pool evicted) | Bumps `restore_epoch` | Forces client re-sync (`POC-12`) |

## 6. Calculations & Worked Examples
- **`restore_epoch` Re-Sync (`POC-12`):** Client workstation synced at `restore_epoch = 1`. Server DB is restored from yesterday's backup and bumps `restore_epoch` to `2`. Next workstation sync sends `last_epoch = 1`; server detects `1 != 2`, returns `RESYNC_REQUIRED (server_epoch = 2)`, and workstation discards stale local cursor before re-pulling state.

## 7. Test Plan (`TC-FND-nnn`)
| Test ID | Kind | Verifies | Scenario & Expected Result |
|---|---|---|---|
| `TC-FND-015` | `int` | `INV-FND-16`, `INV-FND-17`, `POC-04` | `VACUUM INTO` during active `WriterActor` writes produces backup with `PRAGMA integrity_check = ok` and `0` lost committed rows. |
| `TC-FND-016` | `int` | `INV-FND-19` | Backup archive encrypted with `ENCRYPTION_KEY_PATH` fails decryption with wrong key; succeeds with valid key. |
| `TC-FND-017` | `sync` | `INV-FND-18`, `POC-12` | Restoring `{company_id}.db` bumps `restore_epoch` `1 → 2` and triggers `RESYNC_REQUIRED` on stale `epoch=1` sync request. |

## 8. NFR Impact
- **Audit:** Every `BACKUP` and `RESTORE_COMPLETED` writes an immutable `audit_logs` entry (`AGENTS.md` §4.4).
- **Security:** AEAD-encrypted archives at rest (`NĐ 356/2025`, `Luật 116/2025`); master key never logged.
- **Performance:** `VACUUM INTO` runs outside `BEGIN IMMEDIATE` so concurrent readers/writers are not deadlocked; `RTO < 4h` (`< 15m` per client DB).

## 9. Open Questions & Acceptance Checklist
- **Open Questions:**
  1. **Owner Decision `#5` (Windows OS):** Confirmed in chat (`2026-12-07`); awaiting Vincent's `[x]` commit in [OWNER_DECISIONS.md](../OWNER_DECISIONS.md).
- **Definition of Done ("Spec Approved" Gate):**
  - [x] `POC-00`, `POC-04`, `POC-12`, `POC-15` passed.
  - [ ] All `INV-FND-16..19` mapped to `TC-FND-015..017` and reviewed.
  - [ ] Signed off `Draft → Approved`.
