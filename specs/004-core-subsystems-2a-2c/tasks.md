---

description: "Actionable task list for Chặn 2 (2A..2C) — Statutory Master Data, E-Invoices, Fixed Assets, Payroll, CIT & FX Revaluation"
---

# Tasks: Chặn 2 (2A..2C) — Statutory Master Data, E-Invoices, Fixed Assets, Payroll, CIT & FX Revaluation

**Input**: Design documents from `specs/004-core-subsystems-2a-2c/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`, `quickstart.md`

---

## Phase 1: Setup & Migrations

- [ ] T001 Create client migrations `migrations/client/0015_master_data_and_einvoice.sql`, `0016_fixed_assets_and_prepaid.sql`, and `0017_payroll_and_cit.sql` per `data-model.md`

---

## Phase 2: User Story 1 — Chặn 2A: Regime Integrity, Master Data, E-Invoices & Direct Cash/Bank (Priority: P1) 🎯 MVP

- [ ] T002 [P] [US1] Add `default_coa_seed_for_regime(regime_code)` (`TT99_2025` vs `TT133_2016`) in `src/accounting_core/foundation.rs` and wire into `seed_accounts` + unit tests
- [ ] T003 [P] [US1] Create `src/treasury/master_data.rs` implementing `uoms` (`/api/v1/accounting/uoms`), `employees` (`/api/v1/mdm/employees`), `departments` (`/api/v1/mdm/departments`), and `POST /api/v1/treasury/cash/transactions` (Direct Cash/Bank vouchers + e-invoice fields)
- [ ] T004 [P] [US1] Create `src/reporting/tax_ledger.rs` implementing `GET /api/v1/tax/vat-ledger` (Bảng kê 01/GTGT) and export in `src/reporting/mod.rs`
- [ ] T005 [US1] Update `src/accounting_core/vouchers.rs` (`PostVoucherRequest` optional `invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`), `src/treasury/mod.rs`, and `src/lib.rs` to wire all 2A routes

---

## Phase 3: User Story 2 — Chặn 2B: Fixed Assets (`211`/`214`) & Prepaid (`242`) (Priority: P2)

- [ ] T006 [US2] Create `src/assets/mod.rs` implementing `fixed_assets` CRUD (`/api/v1/assets/fixed-assets`), `prepaid_expenses` CRUD (`/api/v1/assets/prepaid`), `POST /api/v1/assets/depreciate-period`, and `POST /api/v1/assets/amortize-period` (exact `Decimal` monthly math, idempotent per `period_code`, `ensure_open_period`, `post_voucher_in_tx`) + unit tests
- [ ] T007 [US2] Export `pub mod assets;` in `src/lib.rs` and register all 2B routes

---

## Phase 4: User Story 3 — Chặn 2C: Payroll (`334`/`338`/`3335`), CIT (`8211`/`3334`) & FX (`413`) (Priority: P3)

- [ ] T008 [P] [US3] Create `src/payroll/mod.rs` implementing `POST/GET /api/v1/payroll/runs` (statutory BHXH/BHYT/BHTN/KPCĐ `338*`, PIT `3335`, net `334`, balanced GL posting) + unit tests
- [ ] T009 [P] [US3] Add `POST /api/v1/tax/cit-provision` (`8211`/`3334`) in `src/reporting/tax_ledger.rs` + unit test
- [ ] T010 [P] [US3] Create `src/accounting_core/fx.rs` implementing `POST/GET /api/v1/accounting/exchange-rates` and `POST /api/v1/accounting/periods/{period_code}/fx-revaluation` (`413` per VAS 10) + unit test
- [ ] T011 [US3] Export `payroll` & `fx` and register all 2C routes in `src/lib.rs`

---

## Phase 5: Integration Tests, OpenAPI, Verification Gate & Review

- [ ] T012 Create `tests/subsystems_2a_2c_integration.rs` covering `401`, `TT133_2016` COA, `uoms`/`employees`/`departments`, e-invoice VAT ledger, Direct Cash/Bank, Fixed Asset depreciation (`214`) + replay + closed-period `422`, Prepaid amortization (`242`), Payroll (`334`/`338`/`3335`), CIT (`8211`/`3334`), and FX revaluation (`413`)
- [ ] T013 Update `docs/api/openapi.yaml` with all 2A..2C paths and schemas
- [ ] T014 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and all PostgreSQL integration suites (`-- --ignored`)
- [ ] T015 Run independent read-only code review (`/requesting-code-review`) and resolve any Critical/Important findings
