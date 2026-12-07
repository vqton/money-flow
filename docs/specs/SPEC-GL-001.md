# `SPEC-GL-001`: Foundation & General Ledger Core

**Status:** `Draft` *(not Approved — no domain code before `Approved`)* | **Module:** `GL` (incl. `FND` core) | **Phase:** `P2`–`P3` | **Spec Due:** `16/01/2027`

---

## 1. Scope, Non-Scope & Traceability

- **In Scope:**
  - Tenant **Company Profile** (`company_id`, `regime` `TT99_2025` / `TT133_2016`, `functional_currency = 'VND'`, per-company `approval_threshold`).
  - **Fiscal Year** (12 contiguous months) & **Accounting Periods** (open / close / reopen, period-lock guard).
  - **Chart of Accounts (COA)** per regime + company-specific custom accounts with mandatory **Internal Accounting Policy** (`TT 99/2025 Đ11.2`).
  - **Voucher Lifecycle** (`DRAFT → POSTED → VOIDED`, non-destructive, `Maker != Checker` SoD), **Double-Entry Validation** (`Decimal`), **Gap-Free Server-Assigned Numbering**.
  - **Opening Balances**, **Trial Balance / Account Balances**, **Multi-Currency Transaction Columns** (`currency_code`, `orig_amount`, `fx_rate`, `amount_vnd`), and atomic **`audit_logs`**.
- **Out of Scope:**
  - Subledger operational workflows (`CASH` 5M check, `INV` costing, `AP`/`AR`, `FA`, `PAY`, `TAX` returns, `CLOSE` 4-step statutory FS, `MIG` `TT 200→99` conversion) — covered by their own specs (`BACKLOG.md`).
  - Multi-entity group consolidation beyond intra-company branches (`03-module-gl.md` §1).
- **BRD & Legal Sources (`TRACEABILITY.csv`):**
  - `BR-GL-001..004` (`docs/brd/03-module-gl.md`), `BR-COMP-001..003`, `BR-COMP-014`, `BR-COMP-018` (`docs/brd/01-legal-matrix.md`), `BR-NFR-001..004`, `BR-NFR-008..009`, `BR-NFR-020` (`docs/brd/14-module-nfr.md`), `docs/brd/02-foundation.md`.
  - Statutes in `Official_text/`: `Luật Kế toán 88/2015/QH13` (`Đ6`), `TT 99/2025/TT-BTC` (`Đ4–6`, `Đ11.2`, `Đ28`), `TT 133/2016/TT-BTC` (`Đ90`, Phụ lục 1).
  - Architecture & ADRs: `AGENTS.md` §4–5, [ADR-0003](../adr/0003-server-derived-identity.md), [ADR-0006](../adr/0006-sod-approval-threshold.md), [ADR-0007](../adr/0007-phase1-functional-currency.md), [ADR-0009](../adr/0009-hybrid-architecture.md).

---

## 2. Domain Model & Invariants (Zero I/O)

- **Entities & Value Objects:** `Company`, `AccountingRegime` (`Tt99_2025 | Tt133_2016`), `FiscalYear`, `AccountingPeriod`, `Account` (`account_code`, `normal_balance`, `is_custom`, `policy_doc_ref`), `Voucher`, `VoucherLine`, `VoucherStatus` (`Draft | Posted | Voided`), `Money = rust_decimal::Decimal`.
- **Invariants (`INV-xx`):**
  - `INV-01` *(BR-GL-001, AGENTS.md §4.1)*: All monetary amounts and FX rates use `rust_decimal::Decimal` (never `f32`/`f64`); `VND` amounts round to 0 decimals (`BR-NFR-020`).
  - `INV-02` *(BR-GL-001, AGENTS.md §4.2)*: Every voucher has `lines.len() >= 2`; per line: `debit >= 0`, `credit >= 0`, `orig_amount >= 0`, `fx_rate > 0`, `currency_code.len() == 3`, NOT (`debit > 0 && credit > 0`), NOT (`debit == 0 && credit == 0`); across lines: `Σ(debit) == Σ(credit) > 0`.
  - `INV-03` *(BR-GL-002, ADR-0007)*: Phase 1 enforces `company.functional_currency == "VND"`. Every line stores `(currency_code, orig_amount, fx_rate, debit, credit)` where `amount_vnd = round_half_up_0(orig_amount * fx_rate)` for `VND`.
  - `INV-04` *(TT 99/2025 Đ11.2, 16-audit-report.md §2.6)*: Adding/modifying a custom account (`is_custom = true`) requires `policy_doc_ref` referencing an uploaded Internal Accounting Policy stating necessity and legal responsibility.
  - `INV-05` *(AGENTS.md §4.3)*: Vouchers and lines are never physically `DELETE`d; voiding transitions `POSTED → VOIDED` with server-assigned `voided_at`, session-derived `voided_by`, and non-empty `void_reason`.
  - `INV-06` *(AGENTS.md §4.5)*: `POST` and `VOID` fail with `PeriodClosed` (`422`) if `accounting_periods.is_closed == 1` for `(company_id, period_year, period_month)`.
  - `INV-07` *(ADR-0006, BR-PRAC-002)*: `VOID` always requires `ChiefAccountant`. `POST` requires `ChiefAccountant` when `company.approval_threshold` is `None` (`NULL`) or `total_amount >= threshold`. Whenever two-step approval applies, `checker_id != maker_id`.
  - `INV-08` *(ADR-0009 §3.2)*: Official `voucher_number` and all timestamps (`created_at`, `posted_at`, `voided_at`, `audit_logs.created_at`) are assigned by the server inside the `BEGIN IMMEDIATE` transaction; gapless per `(company_id, voucher_type, period_year, period_month)`.
  - `INV-09` *(BR-GL-004)*: Intra-company branch transfers/sales carry `intercompany = true` for `CLOSE` elimination.

---

## 3. State Machines

| Entity | State | Trigger | Next State | Guard(s) | Allowed Role(s) | Audit Event |
|---|---|---|---|---|---|---|
| **AccountingPeriod** | *(none/open)* | `close_period` | `CLOSED (1)` | `Admin` forbidden; valid fiscal period | `ChiefAccountant` | `PERIOD_CLOSE` |
| **AccountingPeriod** | `CLOSED (1)` | `reopen_period` | `OPEN (0)` | Non-empty `reason` | `ChiefAccountant` | `PERIOD_REOPEN` |
| **Voucher** | *(new)* | `create_draft` | `DRAFT` | `INV-01..03`, valid COA, tenant auth | `JuniorDataEntry`, `ClientAccountant`, `ChiefAccountant` | `CREATE_VOUCHER` |
| **Voucher** | `DRAFT` | `post_voucher` | `POSTED` | `INV-02`, `INV-06` (period open), `INV-07` (SoD `Maker != Checker` if threshold/NULL), `INV-08` (assign gapless `voucher_number`) | `ChiefAccountant` (or `ClientAccountant` if `total < threshold`) | `POST_VOUCHER` |
| **Voucher** | `POSTED` | `void_voucher` | `VOIDED` | `INV-05` (non-empty `reason`), `INV-06` (period open), `INV-07` (`Maker != Checker`) | `ChiefAccountant` only | `VOID_VOUCHER` |

---

## 4. Data Model & Persistence (`{company_id}.db` + `registry.db`)

- **Placement:**
  - `registry.db`: `companies` (`id`, `code`, `name`, `regime`, `functional_currency`, `approval_threshold`), `users`, `user_company_assignments`, `sessions`, `sync_devices`.
  - `{company_id}.db` (every table retains `company_id` as defense-in-depth):
    - `schema_metadata (schema_version INTEGER, restore_epoch INTEGER)`
    - `fiscal_years (company_id, year, start_date, end_date, regime)`
    - `accounting_periods (company_id, year, month, is_closed, closed_by, closed_at, PRIMARY KEY (company_id, year, month))`
    - `accounts (id, company_id, code, name, normal_balance, regime, is_custom, policy_doc_ref)`
    - `voucher_sequences (company_id, voucher_type, period_year, period_month, last_seq INTEGER, PRIMARY KEY (...))`
    - `vouchers (id, company_id, voucher_type, voucher_number NULL, period_year, period_month, posting_date, description, status, intercompany INTEGER, maker_id, checker_id, void_reason, created_at, posted_at, voided_at)` — `UNIQUE(company_id, voucher_type, period_year, period_month, voucher_number) WHERE voucher_number IS NOT NULL`
    - `voucher_lines (id, voucher_id, company_id, line_no, account_code, currency_code, orig_amount TEXT, fx_rate TEXT, debit TEXT, credit TEXT, dim_dept, dim_project, branch_id)`
    - `audit_logs (id, company_id, actor, action, entity_type, entity_id, details, created_at)` + `BEFORE UPDATE` / `BEFORE DELETE` immutability triggers (`AGENTS.md` §4.3–4.4)
- **Migration Notes:** `migrations/registry/0001_init.sql` and `migrations/client/0001_gl_init.sql`; `PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;`.

---

## 5. Operations & API

| Endpoint / Op | Input | Validation Order | Error Mapping (`AccountingError` → HTTP) | Auth & SoD | Idempotency | Offline Sync (`Mode B`) |
|---|---|---|---|---|---|---|
| `POST /api/v1/companies` | `code, name, regime, functional_currency, approval_threshold` | Session → `Admin` → `VND` check (`INV-03`) → unique `code` | `InvalidVoucher→400`, `Conflict→409`, `Forbidden→403` | `Admin` only; actor from session | `code` unique | Online-only |
| `POST /api/v1/companies/{id}/periods/{y}/{m}/close` | `y, m` | Session → tenant `id` → `ChiefAccountant` → valid `m` | `Forbidden→403`, `InvalidVoucher→400` | `ChiefAccountant` | Upsert `is_closed=1` | Online-only |
| `POST /api/v1/companies/{id}/periods/{y}/{m}/reopen` | `reason` | Session → tenant `id` → `ChiefAccountant` → non-empty `reason` | `Forbidden→403`, `NotFound→404`, `InvalidVoucher→400` | `ChiefAccountant` | State update + audit | Online-only |
| `POST /api/v1/companies/{id}/vouchers` *(Draft)* | `voucher_type, posting_date, description, lines[]` | Session → tenant `id` → `INV-01..03` → COA exists | `InvalidVoucher→400`, `Forbidden→403` | `Junior`, `ClientAccountant`, `ChiefAccountant` | Client `command_uuid` (if synced) | **Draft allowed offline** (`LOCAL_DRAFT → ACCEPTED`) |
| `POST /api/v1/companies/{id}/vouchers/{vid}/post` | — | Session → tenant `id` → `INV-07` SoD → `INV-06` period open → `INV-02` → `INV-08` seq | `PeriodClosed→422`, `Forbidden→403`, `InvalidVoucher→400` | `ChiefAccountant` (or `ClientAccountant < threshold`), `Maker != Checker` | Reject if already `POSTED`/`VOIDED` (`409`) | **Online-only** (never posted offline) |
| `POST /api/v1/companies/{id}/vouchers/{vid}/void` | `reason` | Session → tenant `id` → `ChiefAccountant` → `Maker != Checker` → `INV-06` open → non-empty `reason` | `PeriodClosed→422`, `Forbidden→403`, `Conflict→409` | `ChiefAccountant`, `Maker != Checker` | Reject if already `VOIDED` (`409`) | **Online-only** |
| `GET /api/v1/companies/{id}/trial-balance` | `year, month` | Session → tenant `id` | `Forbidden→403` | Any assigned role (`Auditor` read-only) | Read-only | Online / cached snapshot |

---

## 6. Calculations & Worked Examples

1. **FX Translation & Realized Gain (`BR-GL-002`, `03-module-gl.md` §5.2):**
   - Customer payment received: `10,000 USD` at spot rate `25,400 VND/USD` → `amount_vnd = 10,000 × 25,400 = 254,000,000 VND` (`Dr 1122 / Cr 131`).
   - Carrying AR rate was `25,200 VND/USD` (`252,000,000 VND`) → Realized FX gain = `254,000,000 - 252,000,000 = 2,000,000 VND` (`Cr 515`).
2. **Prepaid Expense Allocation & Rounding (`BR-GL-003`, `BR-NFR-020`):**
   - `120,000,000 VND / 12 months = 10,000,000 VND/month`.
   - For odd totals (e.g. `100,000,000 VND / 12`): months 1–11 = `round_half_up_0(100,000,000 / 12) = 8,333,333 VND` (`11 × 8,333,333 = 91,666,663 VND`); month 12 absorbs remainder = `100,000,000 - 91,666,663 = 8,333,337 VND` so sum equals `100,000,000 VND` exactly.
3. **Trial Balance Equilibrium:** For any period `(year, month)`, `Σ(Opening Dr + Period Dr) == Σ(Opening Cr + Period Cr)` and `Σ(Closing Dr) == Σ(Closing Cr)`.

---

## 7. Test Plan (`TC-GL-nnn`)

| Test ID | Kind | Verifies | Scenario & Expected Result |
|---|---|---|---|
| `TC-GL-001` | `unit` / `prop` | `BR-GL-001`, `INV-02` | Balanced multi-line `Decimal` vouchers pass; `<2` lines, negative, dual-side, zero-line, or `ΣDr != ΣCr` fail (`InvalidVoucher`). |
| `TC-GL-002` | `unit` | `BR-GL-002`, `INV-03` | `10,000 USD × 25,400 = 254,000,000 VND`; non-`VND` `functional_currency` rejected (`400`). |
| `TC-GL-003` | `unit` | `BR-GL-003`, `INV-01` | `100,000,000 / 12` rounding allocates `8,333,333 × 11 + 8,333,337 = 100,000,000` with `0 VND` drift. |
| `TC-GL-004` | `int` | `INV-04`, `TT 99 Đ11.2` | Creating custom account without `policy_doc_ref` fails (`400`); with `policy_doc_ref` succeeds + audits. |
| `TC-GL-005` | `int` | `INV-05`, `BR-NFR-009` | SQLite triggers reject `DELETE` on `vouchers`/`voucher_lines` and `UPDATE`/`DELETE` on `audit_logs`. |
| `TC-GL-006` | `int` | `INV-06` | `POST` or `VOID` in closed period returns `422 PERIOD_CLOSED`; `reopen_period` without reason returns `400`. |
| `TC-GL-007` | `int` | `INV-07`, `ADR-0006` | Same user `Maker == Checker` blocked (`403`); `approval_threshold = NULL` requires `ChiefAccountant` on all `POST`. |
| `TC-GL-008` | `crash` | `INV-08`, `POC-11` | `kill -9` during 50 concurrent voucher posts leaves zero gaps in `voucher_number` and 1:1 `audit_logs` match. |
| `TC-GL-009` | `iso` | `BR-PRAC-001`, `ADR-0009` | User assigned to `PILOT-01` cannot read/post/sync `PILOT-02` (`403`); DB-per-client + `company_id` both enforced. |
| `TC-GL-010` | `sync` | `POC-13`, `ADR-0009` | Offline draft queued for period `2027-07`; period closed on server; sync returns `REJECTED (PERIOD_CLOSED)`. |
| `TC-GL-011` | `prop` | `BR-GL-001` | Random series of posted & voided vouchers preserves Trial Balance `Σ(Closing Dr) == Σ(Closing Cr)`. |

---

## 8. NFR Impact

- **Audit:** Every `CREATE_VOUCHER`, `POST_VOUCHER`, `VOID_VOUCHER`, `PERIOD_CLOSE`, `PERIOD_REOPEN` writes `audit_logs` inside the same `BEGIN IMMEDIATE` transaction (`AGENTS.md` §4.4), using server clock and server session `actor`.
- **Security & Isolation:** Parameterized `rusqlite::params![]` only; DB-per-client + `company_id` guard; server session required on all endpoints.
- **Performance & Backup:** Single writer actor per client DB (`BUSY_TIMEOUT_MS`), WAL + `synchronous=FULL`, encrypted Online Backup API / `VACUUM INTO` (`RPO 24h`, `RTO 4h`).

---

## 9. Open Questions & Acceptance Checklist

- **Open Questions:**
  1. **Owner Confirmation (`#1` SoD, `#2` VND Phase 1, `#5–#8` Hybrid):** Confirmed by owner in chat (`2026-12-07`): `#1` Option A (`NULL` at go-live, `50M VND` later), `#2` Option A (`VND`-only Phase 1), `#5` Windows-first, `#6` 1–3d offline, `#7` PWA drafts only, `#8` concurrent offline drafts allowed. *(Awaiting Vincent's `[x]` commit in `docs/OWNER_DECISIONS.md`.)*
  2. **Voucher Numbering Format:** **Resolved (`2026-12-07`):** Monthly reset `{TYPE}-{YYYYMM}-{NNNN}` (e.g. `PKT-202707-0001`), matching `voucher_sequences` PK `(company_id, voucher_type, period_year, period_month)`.
  3. **TT 133/2016 & TT 99/2025 COA Seed List:** **Resolved (`2026-12-07`):** Verified & extracted directly from `Official_text/` into [COA-SEED-TT99-TT133.md](COA-SEED-TT99-TT133.md) (`182` accounts for `TT 99/2025`, `123` accounts for `TT 133/2016`).
  4. **Unrealized FX Tax Tagging (`03-module-gl.md` §5.2 `[VERIFY]`):** Confirm exact CIT return line mapping for unrealized vs realized FX differences under `Luật 67/2025` & `NĐ 320/2025` (deferred to `SPEC-TAX-001` / `SPEC-CLOSE-001`).
- **Acceptance Checklist ("Spec Approved" Gate):**
  - [ ] Owner confirms `#1` (`ADR-0006`) and `#2` (`ADR-0007`) via commit in `docs/OWNER_DECISIONS.md` *(confirmed in chat `2026-12-07`)*.
  - [ ] `P0` POCs `POC-00..04`, `POC-11`, `POC-13`, `POC-15..17` pass.
  - [x] Open questions #2–#3 resolved (`2026-12-07`).
