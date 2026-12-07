# Database Documentation (`money-flow`)

**Discovery Date:** `2026-12-07`

---

## 1. Current Database State (`VERIFIED`)

- **Active Working Tree (Disk):** **No database engine, SQLite file, schema DDL, or migration files exist on disk** (`VERIFIED`).
- **Git `HEAD` (`bd7c642`) Conflict (`CONFLICT`):** `backend/src/db/schema.rs` and `backend/src/db/migrations/2026_11_26_003_period_guard_triggers.sql` existed at `HEAD` (`bd7c642`) and are marked **`D` (deleted in working tree)** by `git status --short`.
- **Abandoned Draft (`AGENTS.md:107`):** `backend/migrations/20261119000000_init.sql` was an abandoned PostgreSQL draft (also deleted on disk).

---

## 2. Planned Database Design & Invariants (`AGENTS.md` & `docs/brd/`)

Per `AGENTS.md:31, 72-81` and `.env.example:12-13`, the target persistence layer uses **SQLite (`rusqlite`)** with:
- **Zero-Float Storage:** All monetary amounts and balances stored as `TEXT` (mapped to `rust_decimal::Decimal`), never `REAL`/`f32`/`f64`.
- **Parameterized SQL Only:** `rusqlite::params![...]` required; string interpolation prohibited (`AGENTS.md:80`).
- **Non-Destructive Lifecycle:** No physical `DELETE` on vouchers or voucher lines; voiding sets `status = 'VOIDED'`, actor, timestamp, and reason (`AGENTS.md:75`).
- **Atomic Audit Trail:** Every state mutation (`CREATE_VOUCHER`, `VOID_VOUCHER`, `PERIOD_CLOSE`, `PERIOD_REOPEN`, `BACKUP`) executes an insert into `audit_logs` within the same `BEGIN..COMMIT` transaction (`AGENTS.md:58, 76`).
- **Period Lock:** `accounting_periods.is_closed == 1` blocks posting/voiding (`AGENTS.md:77`).
- **Tenant Isolation:** Every client-scoped record isolated by `company_id` (`docs/brd/02-foundation.md:42`, `03-module-gl.md:63`).

---

## 3. Conceptual / Planned Entity Relationship Diagram (`INFERRED` from BRD & `AGENTS.md`)

*(Note: Conceptual model derived from `docs/brd/03-module-gl.md`..`15-module-mig.md` and `AGENTS.md`; not extracted from active DDL on disk.)*

```mermaid
erDiagram
    COMPANY ||--o{ FISCAL_YEAR : has
    COMPANY ||--o{ ACCOUNT : owns
    COMPANY ||--o{ VOUCHER : records
    COMPANY ||--o{ ACCOUNTING_PERIOD : tracks
    COMPANY ||--o{ AUDIT_LOG : logs
    FISCAL_YEAR ||--o{ ACCOUNTING_PERIOD : contains
    VOUCHER ||--|{ VOUCHER_LINE : has
    ACCOUNT ||--o{ VOUCHER_LINE : referenced_by
    ACCOUNT ||--o| POLICY_DOCUMENT : requires_under_TT99_Art11_2
```
