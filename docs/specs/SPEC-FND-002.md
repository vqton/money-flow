# `SPEC-FND-002`: Authentication, Server Sessions & RBAC

**Status:** `Approved` | **Module:** `FND` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P1` | **Spec Due:** `29/12/2026`

> Every section `1–9` is mandatory (`N/A — <reason>` allowed when genuinely inapplicable).

## 1. Scope, Non-Scope & Traceability
- **In Scope:**
  - Server-side authentication in `registry.db` using **Argon2id** password hashing and opaque cryptographically random server **session tokens** (stored hashed with SHA-256 in `sessions`; HTTP-only `Secure` `SameSite=Lax` cookie or `Authorization: Bearer`).
  - **Server-Derived Identity (`ADR-0003`):** `actor` / `created_by` / `posted_by` / `voided_by` extracted exclusively from verified `SessionContext`, never client-supplied JSON.
  - **Tenant Assignment & Isolation (`POC-03`):** `user_company_assignments` binding `(user_id, company_id, role)`; every tenant-scoped endpoint verifies assignment before opening `{company_id}.db`.
  - **RBAC & SoD (`ADR-0006`):** 6 statutory/practice roles (`FirmOwner`, `ChiefAccountant`, `ClientAccountant`, `JuniorDataEntry`, `SystemAdmin`, `Auditor`), typed Axum role extractors, and domain `requires_chief_approval(amount, op, threshold)` + `Maker != Checker`.
- **Out of Scope:**
  - Offline device key unlock & remote wipe (`SPEC-SYNC-001`, `POC-18`).
  - Immutable `audit_logs` trigger definitions (`SPEC-FND-003`).
  - Tax-agent e-filing digital signatures (`SPEC-TAX-001`, `ADR-0005`).
- **BRD & Legal Sources (`TRACEABILITY.csv`):**
  - `BR-NFR-001..004`, `BR-NFR-007..009`, `BR-NFR-011` (`docs/brd/14-module-nfr.md`), `BR-PRAC-001..002` (`docs/brd/12-module-practice.md`), `03-module-gl.md` §2.
  - Statutes: `Luật An ninh mạng 116/2025/QH15`, `Luật Bảo vệ dữ liệu cá nhân 91/2025/QH15`, `NĐ 356/2025/NĐ-CP`.
  - ADRs & POCs: [ADR-0003](../adr/0003-server-derived-identity.md), [ADR-0006](../adr/0006-sod-approval-threshold.md), [ADR-0009](../adr/0009-hybrid-architecture.md), [POC-PLAN.md](../architecture/POC-PLAN.md) (`POC-03`).

## 2. Domain Model & Invariants (Zero I/O)
- **Entities & Value Objects:** `UserId` (`Uuid`), `CompanyId` (`Uuid`), `Role` (`FirmOwner | ChiefAccountant | ClientAccountant | JuniorDataEntry | SystemAdmin | Auditor`), `SessionContext { session_id, user_id, expires_at }`, `CompanyAssignment { user_id, company_id, role }`, `AuthError` (`InvalidCredentials`, `SessionExpired`, `SessionRevoked`, `ForbiddenRole`, `TenantAccessDenied`, `MakerEqualsChecker`).
- **Invariants (`INV-xx`):**
  - `INV-FND-07` *(ADR-0003, AGENTS.md §5)*: Request bodies never supply `actor`/`created_by`; every authenticated handler receives `SessionContext` resolved from `registry.db`.
  - `INV-FND-08` *(POC-03, BR-PRAC-001)*: A user can access `company_id` **only** if an active `user_company_assignments` row exists for `(session.user_id, company_id)` (exception: `SystemAdmin` tenant-provisioning/registry-only routes, which still cannot post/void vouchers).
  - `INV-FND-09` *(03-module-gl.md §2)*: `SystemAdmin`, `FirmOwner`, and `Auditor` are **strictly forbidden** from `CREATE_VOUCHER`, `POST_VOUCHER`, `VOID_VOUCHER`, `PERIOD_CLOSE`, and `PERIOD_REOPEN`. `JuniorDataEntry` may only `CREATE_VOUCHER` (`DRAFT`).
  - `INV-FND-10` *(ADR-0006)*: `requires_chief_approval(amount, op_type, approval_threshold)`: `VOID` always requires `ChiefAccountant`; `POST` requires `ChiefAccountant` when `approval_threshold` is `None` (`NULL`) or `amount >= threshold`. Whenever two-step approval applies, `checker_id != maker_id`.
  - `INV-FND-11` *(AGENTS.md §5)*: Passwords stored exclusively as Argon2id PHC strings; raw session tokens are never stored in DB (only SHA-256 hash) and redacted in all `Debug`/`tracing` output.

## 3. State Machines
| Entity | State | Trigger | Next State | Guard(s) | Allowed Role(s) | Audit Event |
|---|---|---|---|---|---|---|
| **User** | `Active` | `disable_user` | `Disabled` | Target != last active `SystemAdmin`; revoke all active sessions | `SystemAdmin` | `USER_DISABLED` |
| **Session** | *(none)* | `login` | `Active` | Valid username + Argon2id verify; user `Active` | Any active user | `USER_LOGIN` |
| **Session** | `Active` | `logout` / `expire` / `revoke` | `Revoked` | `now >= expires_at` or explicit logout/disable | Owner of session / `SystemAdmin` | `USER_LOGOUT` |
| **Assignment** | `Unassigned` | `assign_user_company` | `Assigned` | Valid `user_id`, `company_id`, `role` | `SystemAdmin` | `USER_COMPANY_ASSIGNED` |

## 4. Data Model & Persistence
- **DB Placement:** Strictly in **`registry.db`** (cross-tenant identity, sessions, RBAC assignments). Client DBs (`{company_id}.db`) store only `maker_id` / `checker_id` / `actor` UUID snapshots in business/audit rows.
- **Tables / Columns / Types (`registry.db`):**
  - `users (id TEXT PRIMARY KEY NOT NULL, username TEXT NOT NULL UNIQUE, display_name TEXT NOT NULL, password_hash TEXT NOT NULL, is_active INTEGER NOT NULL DEFAULT 1, is_system_admin INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL, updated_at TEXT NOT NULL)`
  - `user_company_assignments (user_id TEXT NOT NULL REFERENCES users(id), company_id TEXT NOT NULL REFERENCES companies(id), role TEXT NOT NULL, assigned_at TEXT NOT NULL, assigned_by TEXT NOT NULL, PRIMARY KEY (user_id, company_id))`
  - `sessions (id TEXT PRIMARY KEY NOT NULL, user_id TEXT NOT NULL REFERENCES users(id), token_hash TEXT NOT NULL UNIQUE, created_at TEXT NOT NULL, expires_at TEXT NOT NULL, revoked_at TEXT)` — `expires_at = created_at + SESSION_TTL` (`28,800s` default).
- **Migration Notes:** Added in `migrations/registry/0002_auth_rbac.sql`; `PRAGMA foreign_keys = ON` enforces referential integrity.

## 5. Operations & API
| Op / Endpoint | Input | Validation Order | Error Mapping (`ApiError`) | Auth & SoD | Idempotency | Offline-Sync Behavior |
|---|---|---|---|---|---|---|
| `POST /api/v1/auth/login` | `username, password` | Rate limit → lookup user → Argon2id verify → create session | `InvalidCredentials→401`, `Disabled→403` | Public login endpoint; creates session in `registry.db` | New session per login | Online-only |
| `POST /api/v1/auth/logout` | Session cookie/header | Verify session → set `revoked_at = now` | `Unauthorized→401` | Authenticated user | Idempotent (`204`) | Online-only |
| `GET /api/v1/auth/me` | Session cookie/header | Verify session → load assignments | `Unauthorized→401` | Authenticated user | Read-only | Online-only |
| `POST /api/v1/admin/users` | `username, display_name, password` | Session → `RequireSystemAdmin` → validate password policy | `Unauthorized→401`, `Forbidden→403`, `Conflict→409` | `SystemAdmin` only; `actor` from session | `username` unique | Online-only |
| `POST /api/v1/admin/assignments` | `user_id, company_id, role` | Session → `RequireSystemAdmin` → valid user/company/role | `Forbidden→403`, `NotFound→404` | `SystemAdmin` only | Upsert `(user_id, company_id)` | Online-only |

## 6. Calculations & Worked Examples
- **SoD Approval Threshold (`ADR-0006`):**
  - Client A (`approval_threshold = NULL`, Option A at Go-Live): `ClientAccountant` creates `DRAFT` for `1,000,000 VND`; `POST` requires `ChiefAccountant` with `checker_id != maker_id`.
  - Client B (`approval_threshold = 50,000,000`, Option B): `ClientAccountant` posts `25,000,000 VND` (`< 50M` → allowed); `50,000,000 VND` (`>= 50M` → requires `ChiefAccountant`, `checker_id != maker_id`). Any `VOID` always requires `ChiefAccountant` regardless of amount.

## 7. Test Plan (`TC-FND-nnn`)
| Test ID | Kind | Verifies | Scenario & Expected Result |
|---|---|---|---|
| `TC-FND-007` | `unit` | `INV-FND-10`, `ADR-0006` | `requires_chief_approval` matrix: `NULL` threshold requires Chief for all `POST`; `50M` threshold allows `<50M` `ClientAccountant` `POST` and requires Chief at `>=50M` + all `VOID`; `maker == checker` fails `MakerEqualsChecker`. |
| `TC-FND-008` | `int` | `INV-FND-07`, `INV-FND-11` | `POST /login` verifies Argon2id, returns opaque token, DB stores only `token_hash`; expired/revoked token returns `401`; `Debug` never prints raw password/token. |
| `TC-FND-009` | `iso` | `INV-FND-08`, `POC-03` | User assigned to `PILOT-01` requesting `PILOT-02` returns `403 TENANT_MISMATCH`; `0` rows leaked. |
| `TC-FND-010` | `int` | `INV-FND-09` | `SystemAdmin`, `FirmOwner`, `Auditor`, and `JuniorDataEntry` calling `POST`/`VOID`/`PERIOD_CLOSE` return `403 Forbidden`. |

## 8. NFR Impact
- **Audit:** `USER_LOGIN`, `USER_LOGOUT`, `USER_DISABLED`, `USER_COMPANY_ASSIGNED`, and failed authorization attempts recorded with server-assigned UTC timestamps.
- **Security & PII:** Argon2id hashing, SHA-256 session token hashing, redacted `Debug` wrappers (`rust-security`), zero client-supplied `actor`, parameterized `rusqlite::params![]` only.
- **Performance:** Session lookup by indexed `token_hash` in `registry.db` (`< 1 ms`); Argon2id runs on `spawn_blocking` so Tokio executor threads never block.

## 9. Open Questions & Acceptance Checklist
- **Open Questions:**
  1. **Owner Decisions `#1` (SoD) & `#5` (Windows OS):** Confirmed in chat (`2026-12-07`); awaiting Vincent's `[x]` commit in [OWNER_DECISIONS.md](../OWNER_DECISIONS.md).
  2. **Session Transport:** Confirm HTTP-only cookie + CSRF protection vs `Authorization: Bearer` header for PWA (`SPEC-SYNC-001` / `P1` API wiring).
- **Definition of Done ("Spec Approved" Gate):**
  - [x] `POC-03` tenant isolation verified (`0` cross-tenant leaks).
  - [ ] All `INV-FND-07..11` mapped to `TC-FND-007..010` and reviewed.
  - [ ] Vincent confirms `#1` and `#5` in `OWNER_DECISIONS.md` and signs off `Draft → Approved`.
