---

description: "Actionable, dependency-ordered tasks for resolving all demo & statutory bugs in docs/demo/BUGS.md"
---

# Tasks: Resolve Demo & Statutory Bugs (`010-resolve-demo-bugs`)

**Input**: Design documents from `/specs/010-resolve-demo-bugs/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`, `quickstart.md`

**Organization**: Tasks are grouped by user story (`US1`–`US4`) so each slice can be implemented and verified independently.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`, `US4`)

---

## Phase 1: Setup (Shared Infrastructure)

- [x] T001 [P] Sync `docs/api/openapi.yaml` and `frontend/src/api/schema.d.ts` contract targets from `specs/010-resolve-demo-bugs/contracts/openapi-delta.yaml`
- [x] T002 [P] Create client migration `migrations/client/0021_payroll_adjustments.sql` defining `payroll_adjustments` (`company_id`, `period_code`, `reference_period_code`, `voucher_id`, `delta_gross`, `delta_employer_ins`, `delta_employee_ins`, `delta_pit`, `delta_net`, `reason`, `idempotency_key`, `created_by`, `created_at`, unique `(company_id, idempotency_key)`) per `data-model.md`

---

## Phase 2: Foundational (Blocking Prerequisites)

- [x] T003 [P] Add `validate_vat_rate_for_date(control_pool, vat_rate, posting_date)` in `src/firm/policy_params.rs` checking `VAT_REDUCED_RATE` when `vat_rate == 8%` (rejecting with `422` outside effective dates)
- [x] T004 [P] Add `GET /api/v1/ops/audit-logs` route in `src/ops/mod.rs` and register in `src/lib.rs` (returning `AuditLogEntry` per `contracts/openapi-delta.yaml`)

**Checkpoint**: Migration, `VAT_REDUCED_RATE` policy validator, and `GET /api/v1/ops/audit-logs` route ready.

---

## Phase 3: User Story 1 - Support TT133 Sales Returns & Core Book Visibility (Priority: P1) 🎯 MVP

**Goal**: Fix `TT133_2016` sales returns (`5111` vs `521`) and wire General Ledger, Purchases, and Audit Log screens to real data.

**Independent Test**: `demo_gate` runs `sales-returns` on both `TT99_2025` and `TT133_2016` and passes; `/general-ledger`, `/purchases`, and `/audit` render non-empty demo rows on `0000000099`.

### Backend & Demo Gate (US1)

- [x] T005 [US1] Update `post_sales_return` in `src/trading/sales_return.rs` to query `company_profile.regime_code` (`TT133_2016` -> `"5111"`, `TT99_2025` -> `"521"`) and add unit/integration test coverage in `tests/sales_return_integration.rs`
- [x] T006 [P] [US1] Update `list_trading_purchases` in `src/trading/mod.rs` to include `TRADING_PURCHASE_INVOICE` alongside `TRADING_PURCHASE`
- [x] T007 [US1] Enable `sales-returns` for `TT133_2016` in `scripts/seed_demo.py` and verify `cargo run --bin demo_gate` passes for both `0000000099` and `0000000133`

### Frontend Wiring & Tests (US1)

- [x] T008 [P] [US1] Add `opsApi.listAuditLogs()` and `glApi.generalLedger()` in `frontend/src/api/client.ts`
- [x] T009 [P] [US1] Wire `frontend/src/pages/gl/GeneralLedgerPage.tsx` to `glApi.listAccounts()` and `glApi.generalLedger()` via `useQuery` with error `Alert` and update/add Vitest test in `frontend/src/pages/gl/GeneralLedgerPage.test.tsx`
- [x] T010 [P] [US1] Wire `frontend/src/pages/ops/ClientAuditPage.tsx` to `opsApi.listAuditLogs()` via `useQuery` with search filtering and error `Alert` and add Vitest test in `frontend/src/pages/ops/ClientAuditPage.test.tsx`

**Checkpoint**: US1 (`BUGS.md` #4, #5, #6, #7) independently testable and green.

---

## Phase 4: User Story 2 - Statutory Policy Enforcement & Non-Destructive Payroll Adjustment (Priority: P2)

**Goal**: Enforce `VAT_REDUCED_RATE` across trading/treasury handlers and add non-destructive `payroll_adjustments` (`POST/GET /api/v1/payroll/adjustments`).

**Independent Test**: 8% VAT outside `2025-07-01..=2026-12-31` returns `422`; posting a payroll adjustment creates a `payroll_adjustments` row + balanced GL voucher without mutating `payroll_runs`.

- [x] T011 [P] [US2] Wire `validate_vat_rate_for_date()` into `src/trading/mod.rs`, `src/trading/purchase_invoice.rs`, `src/trading/sales_return.rs`, and `src/treasury/master_data.rs` with contract test in `tests/policy_params_integration.rs`
- [x] T012 [P] [US2] Implement `POST /api/v1/payroll/adjustments` and `GET /api/v1/payroll/adjustments` in `src/payroll/mod.rs` (lock `accounting_periods ... FOR UPDATE`, verify open period, catch `23505` / replay `200`/`409`, post balanced `334`/`338*`/`3335` delta voucher, insert `payroll_adjustments` per `data-model.md`) and register routes in `src/lib.rs`
- [x] T013 [US2] Add `payrollApi.listAdjustments()` / `createAdjustment()` in `frontend/src/api/client.ts` and render adjustments table + modal in `frontend/src/pages/payroll/PayrollPage.tsx` with Vitest assertions in `frontend/src/pages/payroll/PayrollPage.test.tsx`

**Checkpoint**: US2 (`BUGS.md` #1, #2) independently testable and green.

---

## Phase 5: User Story 3 - Construction/Services Navigation & Cash Flow Report Wiring (Priority: P2)

**Goal**: Expose Construction Projects & Service Contracts in navigation and wire Cash Flow Statement (`B 03-DN`) in Financial Statements.

**Independent Test**: Navigate to `/construction` and `/services` from sidebar (`DA-2026-01`, `HD-DV-2026-01` visible); open `/reports` Cash Flow tab (`B 03-DN` data rendered).

- [x] T014 [P] [US3] Register `/construction` (`ConstructionProjectsPage`) and `/services` (`ServiceContractsPage`) routes and sidebar menu items in `frontend/src/App.tsx` and `frontend/src/pages/WorkspacePage.tsx`
- [x] T015 [P] [US3] Add `reportingApi.cashFlow(periodCode)` in `frontend/src/api/client.ts` and replace placeholder tab in `frontend/src/pages/reporting/FinancialStatementsPage.tsx` with live `B 03-DN` table + assertions in `frontend/src/pages/reporting/FinancialStatementsPage.test.tsx`

**Checkpoint**: US3 (`BUGS.md` #8, #10) independently testable and green.

---

## Phase 6: User Story 4 - Responsive Dashboard Layout & Seeder Integrity (Priority: P3)

**Goal**: Fix `1280x800` Dashboard KPI/header overflow and refactor `src/bin/seed_demo_company.rs` to seed business data through validated Actix API routes.

**Independent Test**: Dashboard at `1280x800` shows zero KPI/header clipping; `cargo run --bin seed_demo_company` seeds `0109998888` via HTTP/Actix service and passes invariants.

- [x] T016 [P] [US4] Fix KPI card wrapping/overflow and header user label clipping at `1280x800` in `frontend/src/pages/WorkspacePage.tsx` (and `frontend/src/pages/WorkspacePage.test.tsx`)
- [x] T017 [US4] Refactor `src/bin/seed_demo_company.rs` to seed business transactions via Actix `configure_routes` HTTP endpoints rather than direct SQL `INSERT`s into `vouchers`, `inventory_movements`, `ar_ap_ledger` (keeping `ensure_local_pg_host` safety guard)

**Checkpoint**: US4 (`BUGS.md` #9, #3) independently testable and green.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [x] T018 Run full backend gate (`cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo test -- --include-ignored --test-threads=1`, `cargo run --bin demo_gate`, `cargo run --bin seed_demo_company`)
- [x] T019 Run frontend gate (`npm test`, `npm run build` in `frontend/`) and live `browser` subagent verification across all repaired pages + `1280x800` Dashboard screenshot
- [x] T020 Update `docs/demo/BUGS.md`, `docs/demo/AS_IS.md`, and run `codegraph sync`

---

## Dependencies & Execution Order

- **Phase 1 & 2** (`T001`–`T004`) block `US2` (`T011`, `T012`) and `US1` (`T008`, `T010`).
- **US1 (P1)** -> **US2 (P2)** & **US3 (P2)** (parallelizable) -> **US4 (P3)** -> **Phase 7 Polish**.
- **Suggested MVP**: Complete `Phase 1–3` (`T001`–`T010`) first to unblock `TT133` sales returns and core GL/Purchases/Audit visibility.
