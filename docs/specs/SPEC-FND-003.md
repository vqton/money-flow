# `SPEC-FND-003`: Immutable Audit Log

**Status:** `Approved` | **Module:** `FND` (`domain` / `app` / `store-sqlite`) | **Phase:** `P1` | **Spec Due:** `29/12/2026`

> Every section `1–9` is mandatory (`N/A — <reason>` allowed when genuinely inapplicable).

## 1. Scope, Non-Scope & Traceability
- **In Scope:**
  - Append-only **`audit_logs`** table in every client DB (`{company_id}.db`) and central security/admin audit table in **`registry.db`**.
  - SQLite **`BEFORE UPDATE`** and **`BEFORE DELETE`** immutability triggers (`RAISE(ABORT, 'audit_logs is immutable')`).
  - Atomic audit insertion inside the **same `BEGIN IMMEDIATE` transaction** as every state mutation (`CREATE_VOUCHER`, `POST_VOUCHER`, `VOID_VOUCHER`, `PERIOD_CLOSE`, `PERIOD_REOPEN`, `BACKUP`, `USER_LOGIN`, `USER_COMPANY_ASSIGNED`).
  - **Server-Assigned Identity & Time (`ADR-0003`, `POC-17`):** `actor` (`UserId`) from verified `SessionContext` and `created_at` from server `Clock` (device clocks ignored).
- **Out of Scope:**
  - Business-specific audit payload schemas for subledgers (`SPEC-GL-001`, `SPEC-TAX-001`, etc.).
  - Encrypted off-box backup archives (`SPEC-FND-004`).
- **BRD & Legal Sources (`TRACEABILITY.csv`):**
  - `BR-NFR-008`, `BR-NFR-009` (`docs/brd/14-module-nfr.md`).
  - Statutes: `Luật Kế toán 88/2015/QH13`, `TT 99/2025/TT-BTC` (`Đ28` — lưu trữ, bảo quản tài liệu kế toán).
  - ADRs & POCs: [AGENTS.md](../../AGENTS.md) §4.3–4.4 & §4.8, [ADR-0003](../adr/0003-server-derived-identity.md), [ADR-0009](../adr/0009-hybrid-architecture.md), [POC-PLAN.md](../architecture/POC-PLAN.md) (`POC-11`, `POC-17`).

## 2. Domain Model & Invariants (Zero I/O)
- **Entities & Value Objects:** `AuditEvent { id, company_id, actor, action, entity_type, entity_id, details, created_at }`, `AuditAction` (non-empty ASCII constant), `AuditSink` port trait (`crates/app/src/ports.rs`).
- **Invariants (`INV-xx`):**
  - `INV-FND-12` *(AGENTS.md §4.4, POC-11)*: Every state-mutating use-case writes its `audit_logs` row inside the **exact same** `BEGIN IMMEDIATE` transaction; if the mutation rolls back, no orphan audit row exists, and if the audit write fails, the mutation rolls back.
  - `INV-FND-13` *(AGENTS.md §4.3, BR-NFR-009)*: `audit_logs` is strictly append-only; `UPDATE` and `DELETE` are blocked at **both** application layer (no update/delete methods) and SQLite trigger layer (`BEFORE UPDATE` / `BEFORE DELETE`).
  - `INV-FND-14` *(ADR-0003, POC-17)*: `actor` is server-derived from `SessionContext` (`UserId`) and `created_at` is server UTC RFC-3339 (`Clock::now_rfc3339()`); client-supplied timestamps or actors are never persisted as authoritative audit fields.
  - `INV-FND-15` *(AGENTS.md §5)*: `details` JSON never contains raw passwords, session tokens, or unredacted secrets.

## 3. State Machines
| Entity | State | Trigger | Next State | Guard(s) | Allowed Role(s) | Audit Event |
|---|---|---|---|---|---|---|
| **AuditRecord** | *(none)* | `append_audit` | `Committed` (terminal) | Inside active `BEGIN IMMEDIATE` tx; valid `actor` & server `created_at` | Internal system (triggered by authorized use-case) | *(self)* |
| **AuditRecord** | `Committed` | `UPDATE` / `DELETE` | **Forbidden** | SQLite `BEFORE UPDATE` / `BEFORE DELETE` trigger `RAISE(ABORT)` | None (nobody, including `SystemAdmin`) | — |

## 4. Data Model & Persistence
- **DB Placement:**
  - `registry.db`: `audit_logs` for cross-tenant auth/admin events (`USER_LOGIN`, `USER_LOGOUT`, `USER_DISABLED`, `USER_COMPANY_ASSIGNED`, `CLIENT_DB_PROVISIONED`).
  - `{company_id}.db`: `audit_logs` for all tenant accounting & period events (`company_id` retained on every row).
- **Tables / Columns / Types:**
  - `audit_logs (id TEXT PRIMARY KEY NOT NULL, company_id TEXT, actor TEXT NOT NULL, action TEXT NOT NULL, entity_type TEXT NOT NULL, entity_id TEXT NOT NULL, details TEXT NOT NULL, created_at TEXT NOT NULL)`
  - Indexes: `idx_audit_logs_created_at (created_at)`, `idx_audit_logs_entity (entity_type, entity_id)`.
  - Triggers:
    ```sql
    CREATE TRIGGER trg_audit_logs_no_update BEFORE UPDATE ON audit_logs
    BEGIN SELECT RAISE(ABORT, 'audit_logs is immutable'); END;

    CREATE TRIGGER trg_audit_logs_no_delete BEFORE DELETE ON audit_logs
    BEGIN SELECT RAISE(ABORT, 'audit_logs is immutable'); END;
    ```
- **Migration Notes:** Added in `migrations/registry/0003_audit_logs.sql` and `migrations/client/0002_audit_logs.sql`.

## 5. Operations & API
| Op / Endpoint | Input | Validation Order | Error Mapping (`ApiError`) | Auth & SoD | Idempotency | Offline-Sync Behavior |
|---|---|---|---|---|---|---|
| `AuditSink::record_in_tx(...)` | `tx, company_id, actor, action, entity_type, entity_id, details` | Inside active `BEGIN IMMEDIATE` tx → server `Clock` → parameterized `INSERT` | `Sqlite→500` (rolls back outer tx) | Derived from `SessionContext` | 1:1 with outer tx | Server-only on `POST`/`VOID`/`CLOSE` |
| `GET /api/v1/companies/{id}/audit-logs` | `from, to, action, entity_type, limit, offset` | Session → tenant `id` → role check → bounded `LIMIT` | `Unauthorized→401`, `Forbidden→403` | `Auditor`, `ChiefAccountant`, `FirmOwner` (read-only) | Read-only | Online query |

## 6. Calculations & Worked Examples
- `N/A — Audit log records append-only event metadata with no monetary arithmetic.`

## 7. Test Plan (`TC-FND-nnn`)
| Test ID | Kind | Verifies | Scenario & Expected Result |
|---|---|---|---|
| `TC-FND-011` | `int` | `INV-FND-13` | Executing `UPDATE audit_logs` or `DELETE FROM audit_logs` fails with SQLite `ABORT ('audit_logs is immutable')`. |
| `TC-FND-012` | `crash` | `INV-FND-12`, `POC-11` | Aborting outer `BEGIN IMMEDIATE` tx rolls back both business row and `audit_logs` row (`1:1` parity preserved). |
| `TC-FND-013` | `int` | `INV-FND-14`, `POC-17` | Request with `±48h` skewed device clock records server `Clock::now_rfc3339()` and `SessionContext.user_id`. |
| `TC-FND-014` | `iso` | `INV-FND-15` | Login/admin audit `details` verified free of raw passwords or session tokens. |

## 8. NFR Impact
- **Audit:** Core statutory auditability (`Luật 88/2015`, `TT 99/2025 Đ28`); 100% atomic with mutations.
- **Security:** Immutable triggers prevent silent tampering even from ad-hoc SQL; `Auditor` gets read-only access.
- **Performance:** Single indexed `INSERT` inside existing `BEGIN IMMEDIATE` tx adds `< 0.2 ms` overhead.

## 9. Open Questions & Acceptance Checklist
- **Open Questions:**
  1. None blocking `P1` (`BACKLOG.md` shows `—` blocking Owner Decisions).
- **Definition of Done ("Spec Approved" Gate):**
  - [x] `POC-11` & `POC-17` passed.
  - [ ] All `INV-FND-12..15` mapped to `TC-FND-011..014` and reviewed.
  - [ ] Signed off `Draft → Approved`.
