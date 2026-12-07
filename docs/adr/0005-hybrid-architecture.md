# ADR-0005: Hybrid Architecture (Rust + SQLite DB-per-Client + Command Sync)

**Date:** `2026-12-07`  
**Status:** Proposed (Provisional Default — pending `POC-00..POC-19` & Owner Decisions `#5–#8`)  
**Note on ADR Numbering:** `0005-tax-agent-filing-signature.md` already exists in `docs/adr/` (`Accepted`); this ADR uses `0005-hybrid-architecture.md` per architecture-standardization mandate and may be renumbered to `0009` if strict unique-prefix numbering is enforced.

---

## 1. Context

- **Operating Model:** On-premise central firm server with occasional offline workstation drafting ("Mode A – online", "Mode B – offline") for a Vietnamese accounting service firm (`TT 99/2025/TT-BTC`, `TT 133/2016/TT-BTC`, `Luật Kế toán 88/2015/QH13`).
- **Target Scale (Unverified — requires POC validation):** ~20 concurrent firm users, 50–200 client companies, go-live **`01/07/2027`**. *No throughput or concurrency capacity is claimed as proven until `POC-01..POC-19` pass.*
- **Baseline:** Clean restart from `docs/brd/` (`D11` / [ADR-0004](0004-clean-restart.md)); target architecture only (no domain implementation yet).

---

## 2. Decision (Provisional Default)

1. **Application Shape:** Modular monolith in **Rust (2024 edition) + Axum 0.8 + Tokio**. The central server is the **single source of accounting truth**. Offline mode is strictly for **drafting** — it **never** posts to the general ledger and **never** issues official voucher numbers.
2. **Database Topology (DB-per-Client + `registry.db`):**
   - One SQLite database file per client company (`{CLIENT_DB_DIR}/{company_id}.db`) plus one central `registry.db` (users, client metadata, staff-client assignments, server sessions, registered sync devices, fleet schema state).
   - **Defense-in-Depth:** Every business table in every client DB **still retains `company_id`** as a second isolation layer, verified by automated tenant-isolation tests.
3. **SQLite Driver & Concurrency (`rusqlite`):**
   - Use **`rusqlite`** (not SQLx), **one dedicated writer thread/actor per active client DB**, write transactions opened with **`BEGIN IMMEDIATE`**, separate reader connection pool, `PRAGMA journal_mode = WAL`, `PRAGMA synchronous = FULL`, `PRAGMA foreign_keys = ON` on every connection, backups via SQLite Online Backup API (or `VACUUM INTO`), and scheduled `PRAGMA integrity_check`.
   - *Rationale:* Matches `AGENTS.md`, provides direct Online Backup API and SQLCipher support, and enforces deterministic write serialization.
   - *Reversal Condition:* Switch to SQLx only if **`POC-00`** proves SQLx satisfies `BEGIN IMMEDIATE`, backup API, and SQLCipher encryption with less code and equal reliability.
4. **Authentication & Identity:**
   - **Argon2id** password hashing + **server-side sessions** persisted in `registry.db` (replacing JWT).
   - `actor` / `created_by` / `posted_by` / `voided_by` are **always server-derived** from the verified server session (preserving [ADR-0003](0003-server-derived-identity.md)).
5. **Offline Sync Protocol (Command-Based Outbox/Inbox):**
   - Workstation **Outbox** → Server **Inbox**, idempotent by **command UUID**. **No SQLite file sync** and **no last-write-wins**.
   - Lifecycle states:
     `LOCAL_DRAFT → PENDING_SYNC → UPLOADING → {REJECTED | CONFLICT | ACCEPTED} → POSTED_CENTRALLY → SYNCHRONIZED`
   - **`ACCEPTED` ≠ `POSTED_CENTRALLY`:** Server receipt/validation (`ACCEPTED`) is distinct from GL posting (`POSTED_CENTRALLY`), which still enforces RBAC, `Maker != Checker`, and open-period checks.
6. **Frontend:**
   - **React + TypeScript + Ant Design + TanStack Query**.
   - **PWA** is the provisional default; **Tauri 2 + local SQLite** is selected only if Owner Decision `#7` (`docs/OWNER_DECISIONS.md`) requires offline local accounting-rule pre-calculation (WASM domain).

---

## 3. Mandatory Security, Integrity & Operational Controls

1. **Offline Encryption & Security (`14-module-nfr.md`, `NĐ 356/2025`, `Luật 116/2025`, RPO 24h / RTO 4h):**
   - Local workstation drafts and attachments must be **encrypted at rest with a user-scoped key**.
   - Must support **offline unlock** independent of an active server session (e.g., user-derived KEK/passphrase), plus **remote revocation / wipe** instruction queued in `registry.db` on device loss.
   - PWA requires **HTTPS (internal CA)** and `navigator.storage.persist()` to prevent browser eviction of pending outbox drafts.
   - All backup files (`BACKUP_DIR`) must be encrypted at rest (`SQLCipher` / age / AES-GCM).
2. **Server-Assigned Time & Gapless Voucher Numbering:**
   - All `audit_logs` timestamps and official voucher numbers are assigned **exclusively by the server inside the `BEGIN IMMEDIATE` posting transaction**. Device clocks are **never** trusted (`POC-17`).
   - Voucher sequence numbers are allocated inside the same atomic posting transaction so crashes never leave numbering gaps (`POC-11`).
3. **Single-DB Restore Epoch (`restore_epoch`):**
   - Each client DB stores a monotonic `restore_epoch` integer. Restoring an individual client DB increments its `restore_epoch`.
   - On sync, if the workstation detects `server.restore_epoch != local.restore_epoch`, it **invalidates its sync checkpoint and forces a clean re-sync** (`POC-12`).
4. **Registry ↔ Client DB Consistency:**
   - SQLite does **not** support atomic two-phase commit across two separate DB files (`registry.db` and `{company_id}.db`).
   - Updates flowing from client DBs to `registry.db` (filing deadlines, billing metrics, `PRACTICE` dashboard queues) use an **outbox / eventual-consistency** pattern with explicit acceptable lag (`≤ 5s` online, reconciled on startup/sync).
5. **Fleet Schema Migration:**
   - Schema version is tracked **inside each client DB** (`schema_version`).
   - Fleet migrations must be **stoppable and resumable**, transactional per DB (failure mid-flight leaves zero half-migrated DBs), and the server **refuses to serve** any client DB whose `schema_version` mismatches the running binary (`POC-14`).
6. **Mode B (Offline) Hard Boundaries:**
   - **Online-only operations:** E-invoice issuance/signing/CQT transmission (`NĐ 254/2026`), bank feeds/payments, tax portal exports, and `ADMIN` backup/restore are **prohibited offline**.
   - **No Bypass:** Offline mode can **never** bypass period locks, RBAC, `Maker != Checker`, or statutory regime (`TT 99/2025` / `TT 133/2016`). If an accounting period is closed while an outbox command is pending, the server marks the command **`REJECTED`** with an explicit `PERIOD_CLOSED` reason (`POC-13`).

---

## 4. Consequences & Risk Register

| Risk | Mitigation | Verification (`POC-ID`) |
|---|---|---|
| **Cross-client data leak** | Physical DB-per-client separation + `company_id` column on all tables + session tenant check | `POC-03`, isolation test suite |
| **Duplicate GL posting from offline retry** | Idempotent Inbox keyed by command `UUID` + `LOCAL_DRAFT..SYNCHRONIZED` state machine | `POC-05`, `POC-06` |
| **SQLite write lock contention** | Single writer actor per client DB + `BEGIN IMMEDIATE` + `BUSY_TIMEOUT_MS` + separate readers | `POC-01`, `POC-02` |
| **WAL bloat from long-lived readers** | Bounded read transactions + periodic `PRAGMA wal_checkpoint(TRUNCATE)` | `POC-19` |
| **DB corruption / power loss** | `synchronous = FULL`, Online Backup API / `VACUUM INTO`, periodic `integrity_check`, `kill -9` test | `POC-04`, `POC-15` |
| **Voucher numbering gap on crash** | Sequence increment inside same `BEGIN IMMEDIATE` posting transaction | `POC-11` |
| **Stale client checkpoint after single-DB restore** | `restore_epoch` check on every sync handshake forcing full re-sync | `POC-12` |
| **Schema drift across 50–200 client DBs** | Per-DB `schema_version` + resumable transactional migrator + server version gate | `POC-14` |
| **File handle / connection exhaustion (200 DBs × 20 users)** | Bounded LRU DB-actor cache with idle eviction | `POC-16` |
| **Loss of encrypted offline drafts / attachments** | User-keyed encryption, `navigator.storage.persist()`, remote wipe flag, attachment outbox | `POC-08`, `POC-18` |
| **Regulatory / statutory rule changes** | Date-effective rule tables (`TT 99/2025`, `Luật 48/2024`, `Luật 109/2025`) | BRD `01-legal-matrix.md` |

---

## 5. Rejected Alternatives

- **PostgreSQL:** Rejected for Phase 1 on-premise SME deployment overhead; **revisit only if `POC-01..POC-02` or `POC-16` fail** under 20-user / 200-client load.
- **Microservices / Kafka / Kubernetes:** Over-engineered for a single-server 20-user on-premise accounting practice; rejected.
- **SQLite file on a network share (SMB/NFS):** **Strictly prohibited** — SQLite WAL shared-memory (`-shm`) is unsafe over network filesystems and causes corruption.

---

## 6. Reversal Conditions & Cost of Change

| Decision | Reversal Trigger | Estimated Cost of Reversal |
|---|---|---|
| **`rusqlite` → SQLx** | `POC-00` proves SQLx supports `BEGIN IMMEDIATE`, backup API, SQLCipher with less code | Low (before `P1`; isolated to `infrastructure/database`) |
| **DB-per-client → Shared DB (`company_id`)** | `POC-14` (200-DB migration) or `POC-16` (FD limits) fails | Medium (high if deferred past `P2`; `company_id` column already present) |
| **SQLite → PostgreSQL** | `POC-01`/`POC-02` write contention fails target 20-user SLA | High (SQL dialect, backup, deployment rewrite; decide before `P1`) |
| **Server Sessions → JWT** | Stateless multi-node horizontal scaling required | Low (before `P1`; isolated to `infrastructure/authentication`) |
| **PWA → Tauri 2 + Local SQLite** | Owner Decision `#7` requires WASM/local accounting pre-calculation or browser storage proves unreliable in `POC-18` | Medium (frontend wrapper + local SQLite store; decide `< P1`) |
