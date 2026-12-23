---

description: "Actionable task list for Chặn 1 — Statutory Books & Full TT99/2025 Financial Statements"
---

# Tasks: Chặn 1 — Statutory Books & Full TT99/2025 Financial Statements

**Input**: Design documents from `specs/003-statutory-books-and-bctc/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: User story label (`US1`, `US2`, `US3`, `US4`)

---

## Phase 1: Setup & Foundational

- [ ] T001 Verify baseline `cargo test` and module layout (`src/accounting_core/mod.rs`, `src/reporting/mod.rs`, `src/lib.rs`)

---

## Phase 2: User Story 1 — Opening Balances & General Ledger / NKC (Priority: P1) 🎯 MVP

**Goal**: Implement `POST/GET /api/v1/accounting/opening-balances` and `GET /api/v1/accounting/general-ledger` (`Sổ cái` + `Nhật ký chung`).

- [ ] T002 [US1] Create `src/accounting_core/books.rs` with `post_opening_balances`, `get_opening_balances`, `get_general_ledger`, and unit tests for opening-balance validation (`SUM(debit) == SUM(credit) > 0`, no dual debit/credit)
- [ ] T003 [US1] Export `pub mod books;` in `src/accounting_core/mod.rs` and register `post_opening_balances`, `get_opening_balances`, `get_general_ledger` in `src/lib.rs`
- [ ] T004 [US1] Add PG integration assertions in `tests/reporting_integration.rs` covering `401` unauthenticated, `422` unbalanced opening balances, `201 -> 200` idempotent replay, and `general-ledger` opening/period/closing balance reconciliation

---

## Phase 3: User Story 2 — Statutory `B 01-DN` & `B 02-DN` Prior Period (Priority: P2)

**Goal**: Upgrade `B 01-DN` with full TT99/2025 line codes (`100`..`440`), non-netting `131`/`331` advances (`312`/`132`), `214*` contra-asset, and `opening_amount`; add `prior_period` to `B 02-DN`.

- [ ] T005 [P] [US2] Create `src/reporting/b01_dn.rs` implementing `balance_sheet` (`B 01-DN`) with `lines: Vec<BalanceSheetLineDto>`, per-partner `ar_ap_ledger` non-netting (`131` vs `312`, `311` vs `132`), `214*` contra-asset, and fiscal-year `opening_amount`, plus unit tests
- [ ] T006 [P] [US2] Refactor `income_statement` (`B 02-DN`) in `src/reporting/mod.rs` to include `prior_period: Option<IncomeStatementSummaryDto>` (`compare_to` or previous month) and export `pub mod b01_dn;`
- [ ] T007 [US2] Update `src/lib.rs` to point `balance_sheet` to `reporting::b01_dn::balance_sheet` and add PG test in `tests/reporting_integration.rs` verifying non-netting `131`/`312` & `311`/`132`, `214*`, `opening_amount`, `is_balanced == true`, and `B 02-DN` `prior_period`

---

## Phase 4: User Story 3 — `B 03-DN` Cash Flow Statement (Direct Method) (Priority: P3)

**Goal**: Implement `GET /api/v1/reports/cash-flow` (`B 03-DN`) with Direct Method cash flow allocation and exact cash reconciliation (`opening_cash + net_cash_flow == closing_cash`).

- [ ] T008 [US3] Create `src/reporting/cash_flow.rs` implementing proportional counterpart allocation, `HĐKD`/`HĐĐT`/`HĐTC` line classification, internal `111<->112` exclusion, `cash_flow_statement` endpoint, and unit tests (including multi-line conservation)
- [ ] T009 [US3] Export `pub mod cash_flow;` in `src/reporting/mod.rs`, register in `src/lib.rs`, and add PG test in `tests/reporting_integration.rs` verifying `closing_cash == B 01-DN line 110` and `is_reconciled == true`

---

## Phase 5: User Story 4 — `B 09-DN` Financial Statement Notes (Priority: P4)

**Goal**: Implement `GET /api/v1/reports/financial-notes` (`B 09-DN`) reconciling with `B 01-DN` and `B 02-DN`.

- [ ] T010 [US4] Create `src/reporting/financial_notes.rs` implementing `financial_notes` (`company_profile`, `cash_breakdown`, `receivables_payables`, `inventory_summary`, `fixed_assets`, `taxes`, `equity`, `pnl_breakdown`) and unit tests
- [ ] T011 [US4] Export `pub mod financial_notes;` in `src/reporting/mod.rs`, register in `src/lib.rs`, and add PG test in `tests/reporting_integration.rs`

---

## Phase 6: OpenAPI, Verification Gate & Code Review

- [ ] T012 Update `docs/api/openapi.yaml` with `/accounting/opening-balances`, `/accounting/general-ledger`, `/reports/cash-flow`, `/reports/financial-notes`, and extended `BalanceSheet` / `IncomeStatement` schemas
- [ ] T013 Run sequential Rust verification gate: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
- [ ] T014 Run live PostgreSQL integration suites: `reporting_integration`, `period_closing_integration`, `trading_gl_integration`, `db_integrity`, `sales_return_integration`, `ar_ap_allocation_integration` (`-- --ignored`)
- [ ] T015 Run independent read-only code review (`/requesting-code-review`) and resolve any Critical/Important findings
