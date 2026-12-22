---

description: "Actionable task list for Wave 10.16b — UC-10 Bank Account GL Derivation, Inventory Movements List & PG Test Sync"
---

# Tasks: UC-10 Bank Account GL Derivation & Inventory Movements List

**Input**: Design documents from `specs/001-uc10-bank-gl-inventory-list/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: User story label (`US1`, `US2`, `US3`)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Confirm baseline and existing schema/test harness readiness.

- [ ] T001 Verify Rust toolchain (`cargo --version`) and local PostgreSQL (`127.0.0.1:5432`) connectivity per `specs/001-uc10-bank-gl-inventory-list/quickstart.md`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Shared DTO/helper verification before user story implementation.

- [ ] T002 Inspect `validate_cash_or_bank_account` in `src/treasury/mod.rs` and `list_trading_sales` pattern in `src/trading/mod.rs` (no new migrations required per `data-model.md`)

**Checkpoint**: Foundation ready — US1, US2, and US3 can proceed.

---

## Phase 3: User Story 1 — Bank Account GL Derivation (UC-10) (Priority: P1) 🎯 MVP

**Goal**: Derive `112*` GL account from `bank_accounts.gl_account_code` (`data-model.md`: `BankAccount.gl_account_code`) when `bank_account_id` is supplied on AR receipts and AP payments.

**Independent Test**: Post `POST /api/v1/treasury/ar/receipts` and `POST /api/v1/treasury/ap/payments` with `bank_account_id` (`gl_account_code = "1121"`/`"1122"`), verify GL lines debit/credit `1121`/`1122`, `404` on missing/cross-tenant `bank_account_id`, and `422` on conflicting `cash_account_code`.

### Tests for User Story 1 (TDD — write failing tests first)

- [ ] T003 [P] [US1] Add unit test `resolve_account_choice_handles_bank_conflict_and_defaults` in `src/treasury/mod.rs`
- [ ] T004 [P] [US1] Add PG integration assertions for `bank_account_id` GL derivation, `404` missing/cross-tenant, and `422` conflict in `tests/ar_ap_allocation_integration.rs`

### Implementation for User Story 1

- [ ] T005 [US1] Add `#[serde(default)] pub bank_account_id: Option<i64>` to `CustomerReceiptRequest` and `SupplierPaymentRequest` in `src/treasury/mod.rs` (depends on T003)
- [ ] T006 [US1] Implement `resolve_account_choice` and `resolve_settlement_cash_account` (scoped by `company_id`, validating `BankAccount.gl_account_code` via `validate_cash_or_bank_account`) and wire into `record_customer_receipt` and `record_supplier_payment` in `src/treasury/mod.rs`
- [ ] T007 [US1] Add `bank_account_id` property to `CustomerReceiptRequest` and `SupplierPaymentRequest` in `docs/api/openapi.yaml` per `specs/001-uc10-bank-gl-inventory-list/contracts/openapi-delta.yaml`

**Checkpoint**: `cargo test --lib resolve_account_choice` and `cargo test --test ar_ap_allocation_integration -- --ignored` pass.

---

## Phase 4: User Story 2 — Inventory Movements List Endpoint (Priority: P2)

**Goal**: Provide `GET /api/v1/trading/movements` returning chronological inventory movements (`RECEIPT`, `ISSUE`, `RETURN_OUT`, `RETURN_IN`, `TRANSFER_OUT`, `TRANSFER_IN`) including nullable `InventoryMovement.voucher_id` (`data-model.md`).

**Independent Test**: Call `GET /api/v1/trading/movements` unauthenticated (`401`) and authenticated after multi-line purchase/transfer (`200` with `warehouse_name`, `item_sku`, `qty`, `total_value`, `status`).

### Tests for User Story 2 (TDD — write failing test first)

- [ ] T008 [US2] Add `401` and `200` assertions for `GET /api/v1/trading/movements` in `wave_10_16_multiline_purchase_invoice` inside `tests/trading_gl_integration.rs`

### Implementation for User Story 2

- [ ] T009 [US2] Implement `InventoryMovementSummaryDto` and `#[get("/api/v1/trading/movements")] pub async fn list_inventory_movements` in `src/trading/mod.rs` (scoped by `m.company_id = $1`, `LEFT JOIN vouchers` for nullable `InventoryMovement.voucher_id`, `LIMIT 200`)
- [ ] T010 [US2] Register `.service(trading::list_inventory_movements)` in `src/lib.rs`
- [ ] T011 [P] [US2] Document `/trading/movements` and `InventoryMovementSummary` in `docs/api/openapi.yaml` per `specs/001-uc10-bank-gl-inventory-list/contracts/openapi-delta.yaml`

**Checkpoint**: `cargo test --test trading_gl_integration wave_10_16_multiline_purchase_invoice -- --ignored` passes.

---

## Phase 5: User Story 3 — Legacy PostgreSQL Test Alignment (Priority: P3)

**Goal**: Align `wave_10_9` and `wave_10_7` with Wave 10.15 `CLOSING_ENTRIES` blocking rule before `close`.

**Independent Test**: Run `cargo test --test trading_gl_integration -- --ignored` and `cargo test --test db_integrity -- --ignored` with zero failures.

- [ ] T012 [P] [US3] Update `wave_10_9_trading_gl_ar_ap_reconciliation_roundtrip` in `tests/trading_gl_integration.rs` to assert `close` returns `422` while `5xx..8xx` are unclosed, call `POST /api/v1/accounting/periods/2026-12/closing-entries`, and then assert `close` returns `200 OK`
- [ ] T013 [P] [US3] Update `wave_10_7_reversal_triggers_period_lock_and_concurrent_receipt` in `tests/db_integrity.rs` to call `POST /api/v1/accounting/periods/2026-12/closing-entries` before `POST /api/v1/accounting/periods/2026-12/close`

**Checkpoint**: Both `trading_gl_integration` and `db_integrity` pass 100%.

---

## Phase 6: Polish & Cross-Cutting Verification

**Purpose**: Full Rust quality gate, independent review, and spec compliance.

- [ ] T014 Run `cargo fmt`, `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` sequentially per `specs/001-uc10-bank-gl-inventory-list/quickstart.md`
- [ ] T015 Run all 6 live PostgreSQL integration suites (`trading_gl_integration`, `db_integrity`, `sales_return_integration`, `ar_ap_allocation_integration`, `period_closing_integration`, `reporting_integration`) with `-- --ignored`
- [ ] T016 Run independent read-only code review (`/requesting-code-review`) on all modified files and resolve any findings before final report

---

## Dependencies & Execution Order

- **Phase 1–2**: Complete first.
- **US1 (T003–T007)**, **US2 (T008–T011)**, and **US3 (T012–T013)**: Independent across files (`src/treasury/mod.rs` vs `src/trading/mod.rs` + `src/lib.rs` vs `tests/db_integrity.rs`), except `docs/api/openapi.yaml` and `tests/trading_gl_integration.rs` should be edited sequentially.
- **Phase 6 (T014–T016)**: Runs after US1, US2, and US3 complete.
