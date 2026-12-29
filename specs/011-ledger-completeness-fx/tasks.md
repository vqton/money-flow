---

description: "Task list for 011-ledger-completeness-fx: Subledger Reversal, Asset Disposal, and Multi-Currency Settlement FX"
---

# Tasks: Subledger Reversal, Asset Disposal, and Multi-Currency Settlement FX

**Input**: Design documents from `/specs/011-ledger-completeness-fx/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`, `quickstart.md`

**Tests**: Unit tests (`--lib`) and live PostgreSQL HTTP contract tests (`tests/ledger_completeness_fx_integration.rs`) are included per project Constitution Principle IV.

**Organization**: Tasks are grouped by user story (`US1`, `US2`, `US3`) to enable independent implementation and verification.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`)
- Include exact file paths in descriptions

## Path Conventions

- Backend source: `src/`, `migrations/client/`, `tests/`, `docs/api/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Create the client database migration and OpenAPI contract updates shared across stories.

- [X] T001 Create client migration `migrations/client/0022_ledger_completeness_fx.sql` adding `project_costs.voucher_id`, `fixed_assets.disposed_at`, `fixed_asset_disposals` (`proceeds_amount`, `vat_rate`, `vat_amount`, `UNIQUE (company_id, asset_id)`, `UNIQUE (company_id, idempotency_key)`), `ar_ap_ledger` (`currency_code`, `foreign_amount`, `exchange_rate`), and `ar_ap_allocations` (`foreign_amount`, `realized_fx_diff`) per `specs/011-ledger-completeness-fx/data-model.md`
- [X] T002 [P] Update `docs/api/openapi.yaml` with `/assets/{id}/dispose`, `/assets/disposals`, `DisposeAssetRequest`, `FixedAssetDisposal`, and multi-currency receipt/payment fields from `specs/011-ledger-completeness-fx/contracts/openapi-delta.yaml`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Link `project_costs` to GL vouchers so subledger reversal (`US1`) can locate WIP subledger rows deterministically.

- [X] T003 Update `record_project_cost` in `src/industries/mod.rs` to persist `voucher_id` (`data-model.md` `project_costs.voucher_id`) returned by `post_voucher_in_tx` when inserting into `project_costs`

**Checkpoint**: Migration `0022` and `project_costs.voucher_id` linkage ready — user story phases can now proceed.

---

## Phase 3: User Story 1 - Atomic Subledger Void & Reversal (Priority: P1) 🎯 MVP

**Goal**: Allow `POST /api/v1/accounting/vouchers/{id}/void` to atomically reverse linked `inventory_movements` (with `inventory_balances` negative-stock guard) and linked `project_costs` (`154`/WIP), while blocking voids on vouchers with active `ar_ap_allocations`.

**Independent Test**: Post a goods receipt and a project WIP cost voucher, void both via `/void`, confirm contra subledger entries and zero GL-vs-subledger variance (`156` and `154`), and confirm negative-stock or active-allocation voids fail with `422`.

### Tests for User Story 1

- [X] T004 [P] [US1] Add unit tests in `src/accounting_core/vouchers.rs` for inventory movement reversal delta calculation (receipt vs issue, negative stock rejection) and reversal eligibility checks
- [X] T005 [P] [US1] Add US1 scenarios in `tests/ledger_completeness_fx_integration.rs` covering atomic inventory receipt void (`156` + `inventory_balances` = 0), negative-stock void rejection (`422`), active `ar_ap_allocations` void rejection (`422`), and project WIP cost void (`154` = `project_costs` SUM)

### Implementation for User Story 1

- [X] T006 [US1] Implement active `ar_ap_allocations` guard (`422 ACTIVE_ALLOCATION_EXISTS`) in `void_voucher` (`src/accounting_core/vouchers.rs`)
- [X] T007 [US1] Implement deterministic-order `inventory_balances` `FOR UPDATE` locking, negative-stock guard (`422 NEGATIVE_STOCK_ON_REVERSAL`), balance adjustment, and contra `inventory_movements` (`movement_type = 'REVERSAL'`, `voucher_id = rev_id`) insertion in `src/accounting_core/vouchers.rs`
- [X] T008 [US1] Implement linked `project_costs` contra insertion (`amount = -orig_amount`, `voucher_id = rev_id` per `data-model.md` `project_costs.voucher_id`) in `void_voucher` (`src/accounting_core/vouchers.rs`), removing the blanket `UNSUPPORTED_REVERSAL_INVENTORY`/`PROJECT_COST` rejection when subledger rows exist

**Checkpoint**: User Story 1 is independently functional and verified.

---

## Phase 4: User Story 2 - Fixed Asset Disposal & Liquidation (Priority: P2)

**Goal**: Provide `POST /api/v1/assets/{id}/dispose` and `GET /api/v1/assets/disposals` to derecognize active fixed assets (`211`/`213`, `214`, `811`), optionally book proceeds + VAT (`1111`/`1121`/`131`, `711`, `3331`), enforce `23505` idempotency, and exclude disposed assets from future depreciation runs.

**Independent Test**: Create and depreciate a fixed asset, dispose it with proceeds + VAT, verify `201` -> `200` idempotent replay, `409` conflict, balanced GL voucher, and `0` depreciation in the next period.

### Tests for User Story 2

- [X] T009 [P] [US2] Add unit tests in `src/assets/mod.rs` for `build_asset_disposal_lines` (zero proceeds scrap, zero NBV, and positive proceeds + VAT)
- [X] T010 [P] [US2] Add US2 HTTP contract scenarios in `tests/ledger_completeness_fx_integration.rs` covering `401`, `201 -> 200` replay, `409` conflict, `422` closed-period / duplicate-disposal, `GET /api/v1/assets/disposals`, and exclusion from subsequent `depreciate_period`

### Implementation for User Story 2

- [X] T011 [US2] Add `DisposeAssetRequest`, `FixedAssetDisposalDto`, and pure `build_asset_disposal_lines` in `src/assets/mod.rs` validating `proceeds_amount >= 0`, `vat_rate >= 0`, `vat_amount >= 0` (`data-model.md` `fixed_asset_disposals.proceeds_amount`, `vat_rate`, `vat_amount`), and `validate_vat_rate_for_date`
- [X] T012 [US2] Implement `dispose_fixed_asset` (`POST /api/v1/assets/{id}/dispose`) and `list_asset_disposals` (`GET /api/v1/assets/disposals`) in `src/assets/mod.rs` with `accounting_periods FOR UPDATE` lock, `23505` idempotency replay/conflict, `fixed_assets.is_active = FALSE` + `disposed_at` (`data-model.md` `fixed_assets.disposed_at`), and `DISPOSE_FIXED_ASSET` `audit_logs` insert
- [X] T013 [US2] Register `dispose_fixed_asset` and `list_asset_disposals` routes in `src/lib.rs`

**Checkpoint**: User Stories 1 and 2 both work independently.

---

## Phase 5: User Story 3 - Multi-Currency AR/AP Settlement & Realized FX Gain/Loss (Priority: P3)

**Goal**: Support foreign-currency AR/AP open invoices and multi-currency customer receipts (`131`) / supplier payments (`331`) that clear invoices at booked VND rates and automatically post realized FX gain (`515`) or loss (`635`).

**Independent Test**: Book a USD customer invoice (`@ 25,000`) and a USD supplier invoice (`@ 25,000`), settle at `25,500`, verify foreign and VND open balances reach `0.0000`, `515` books receipt gain, and `635` books payment loss.

### Tests for User Story 3

- [X] T014 [P] [US3] Add unit tests in `src/treasury/mod.rs` and `src/treasury/allocation.rs` for realized FX gain (`515`) / loss (`635`) calculation on full and partial foreign-currency settlements and currency-mismatch rejection
- [X] T015 [P] [US3] Add US3 HTTP contract scenarios in `tests/ledger_completeness_fx_integration.rs` covering foreign-currency invoice creation, full & partial USD receipt/payment FX clearing (`515`/`635`), currency mismatch `422`, and `200`/`409` idempotency

### Implementation for User Story 3

- [X] T016 [US3] Extend `CreateVoucherRequest` (optional `ar_ap_subledger` with `currency_code`, `foreign_amount`, `exchange_rate` per `data-model.md` `ar_ap_ledger.currency_code`, `foreign_amount`, `exchange_rate`) in `src/accounting_core/vouchers.rs` (or `src/treasury/mod.rs`) so foreign-currency AR/AP open invoices can be recorded cleanly
- [X] T017 [US3] Extend `AllocationInput` / `apply_allocations_in_tx` and `list_open_invoices` in `src/treasury/allocation.rs` to validate matching `currency_code`, compute proportional `foreign_amount` and `realized_fx_diff` (`data-model.md` `ar_ap_allocations.foreign_amount`, `realized_fx_diff`), and clear exact remaining VND on full foreign settlement
- [X] T018 [US3] Extend `CustomerReceiptRequest` / `record_customer_receipt` and `SupplierPaymentRequest` / `record_supplier_payment` in `src/treasury/mod.rs` to accept `currency_code`, `foreign_amount`, `exchange_rate` (`data-model.md` `ar_ap_ledger.*`), post balanced VND GL lines including `515` / `635` realized FX, and persist foreign-currency `ar_ap_ledger` rows

**Checkpoint**: All 3 user stories are independently functional and tested.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Final verification, CodeGraph sync, and review gate across all modified crates and live PostgreSQL tests.

- [X] T019 Run sequential Rust verification gate (`cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo test --test ledger_completeness_fx_integration -- --ignored`) and `codegraph sync`
- [X] T020 Run `/requesting-code-review` on `011-ledger-completeness-fx` and resolve any findings before commit

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: `T001`–`T002` — start immediately (`T002` parallel with `T001`).
- **Phase 2 (Foundational)**: `T003` — depends on `T001`.
- **Phase 3 (US1)**: `T004`–`T008` — depends on `T001`, `T003`.
- **Phase 4 (US2)**: `T009`–`T013` — depends on `T001` (independent of US1).
- **Phase 5 (US3)**: `T014`–`T018` — depends on `T001` (independent of US1/US2).
- **Phase 6 (Polish)**: `T019`–`T020` — depends on Phases 3, 4, 5.

### Parallel Opportunities

- `T001` and `T002` can run in parallel.
- Once `T001` + `T003` finish, US1 (`T004`–`T008`), US2 (`T009`–`T013`), and US3 (`T014`–`T018`) touch separate modules (`vouchers.rs`, `assets/mod.rs`, `treasury/*`) and can be developed in parallel, sharing `tests/ledger_completeness_fx_integration.rs` sequentially at integration-test time.

---

## Implementation Strategy

### MVP First (User Story 1 Only)
1. Complete `T001`–`T003` (Migration + OpenAPI + `project_costs.voucher_id`).
2. Complete `T004`–`T008` (US1 Subledger Void & Reversal).
3. Validate US1 unit + PG integration tests independently.

### Incremental Delivery
1. US1 (`T004`–`T008`) → Atomic subledger reversal complete.
2. US2 (`T009`–`T013`) → Fixed asset disposal complete.
3. US3 (`T014`–`T018`) → Multi-currency AR/AP settlement FX (`515`/`635`) complete.
4. Polish (`T019`–`T020`) → Full workspace gate, `codegraph sync`, and `/requesting-code-review`.
