---

description: "Task list for feature 019-opening-balances-subledger-core"
---

# Tasks: Opening Balance & Subledger Cutover Core (Backend)

**Input**: Design documents from `/specs/019-opening-balances-subledger-core/`  
**Prerequisites**: `plan.md`, `spec.md`, `brd.md`, `research.md`, `data-model.md`, `contracts/opening-balances-api.md`

**Tests**: Unit tests (`--lib`) and live PostgreSQL integration tests (`tests/opening_subledger_integration.rs`) included in TDD order before implementation.

---

## Phase 1: Migration & TDD Tests (Red)

- [x] T001 Create client migration `migrations/client/0023_opening_subledger.sql` (`opening_ar_ap_items`, `opening_inventory_items` per `data-model.md#Migration`)
- [x] T002 [P] Add unit tests in `src/accounting_core/books.rs` (`is_control_opening_account`, `validate_opening_cutover` rejecting `131`/`331`/`15x` naked GL rows, subledger roll-up equilibrium, and FX `VND` rounding)
- [x] T003 [P] Create live PostgreSQL TDD integration test `tests/opening_subledger_integration.rs` covering atomic GL+AR/AP+Inventory cutover, AR/AP & Trading reconciliations (`difference == 0`), Day 1 receipt & sale consumption, `422 CONTROL_ACCOUNT_REQUIRES_SUBLEDGER`, `200`/`409` idempotency, and safe `FULL_REVERSAL` replacement vs `422` blocked replacement

---

## Phase 2: User Story 1 & 2 - Atomic Subledger Cutover & Control Guard (Priority: P1/P2) 🎯 MVP

- [x] T004 [US1] Add `OpeningArApItemInput`, `OpeningInventoryItemInput`, `OpeningBalancesSnapshotDto`, `is_control_opening_account`, and subledger-to-GL roll-up in `src/accounting_core/books.rs` (`data-model.md#API DTOs`)
- [x] T005 [US1] Implement atomic cutover persistence in `post_opening_balances` (`src/accounting_core/books.rs`): lock `accounting_periods FOR UPDATE` -> validate open period & partners/items/warehouses -> insert `OPENING_BALANCES` voucher -> seed `ar_ap_ledger`, `opening_ar_ap_items`, `inventory_balances`, `inventory_movements` (`OPENING`), `opening_inventory_items`, and `audit_logs`, plus `23505` `200`/`409` idempotency handling

---

## Phase 3: User Story 3 - Snapshot Retrieval & Safe Replacement (Priority: P3)

- [x] T006 [US3] Implement safe `FULL_REVERSAL` replacement when a prior `OPENING_BALANCES` voucher exists without downstream live activity (and `422 OPENING_REPLACEMENT_BLOCKED` when downstream vouchers/allocations/movements exist) in `src/accounting_core/books.rs`
- [x] T007 [US3] Upgrade `get_opening_balances` in `src/accounting_core/books.rs` to return `OpeningBalancesSnapshotDto` (`rows`, `ar_ap_items`, `inventory_items`) and update `docs/api/openapi.yaml`

---

## Phase 4: Verification & Review

- [x] T008 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and live PG integration test `cargo test --test opening_subledger_integration -- --ignored --nocapture`, plus `/requesting-code-review`
