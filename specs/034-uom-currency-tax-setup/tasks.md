---

description: "Task list for UOM Lifecycle, Currency Exchange Rates & Statutory Tax Reference"
---

# Tasks: UOM Lifecycle, Currency Exchange Rates & Statutory Tax Reference

**Input**: Design documents from `/specs/034-uom-currency-tax-setup/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/uom-currency-tax-api.md`, `quickstart.md`

**Tests**: Rust unit + PG integration tests (`#[ignore]`) and Vitest DOM behavioral tests are included per Constitution Principle IV.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`, `US4`)
- Exact file paths included in descriptions

---

## Phase 1: Backend Schema, UOM `PATCH`, and Exchange Rates (`US1` & `US2` Backend)

- [X] T001 Reused existing `exchange_rates` schema (`migrations/client/0015_master_data_and_einvoice.sql` with `rate_date`) and `src/accounting_core/fx.rs` (dropped redundant `0027_exchange_rates.sql`)
- [X] T002 [P] [US1] [US2] Write live PG integration test (`401`, UOM `PATCH` rename + deactivate + `audit_logs`, FX rate upsert + `422` non-positive rate / invalid currency) in `tests/master_setup_integration.rs`
- [X] T003 [US1] [US2] Implement `PatchUomRequest` (`PatchUomRequest.name`, `PatchUomRequest.is_active`), `PATCH /api/v1/accounting/uoms/{id}`, and unit tests in `src/treasury/master_data.rs` (reused `src/accounting_core/fx.rs` for `GET/POST /api/v1/accounting/exchange-rates`)
- [X] T004 [US1] [US2] Register new routes in `src/lib.rs` and run `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`

**Checkpoint**: Backend UOM `PATCH` and Exchange Rates endpoints verified

---

## Phase 2: Frontend API Client (`US1` & `US2` Contracts)

- [X] T005 Add `ExchangeRateDto`, `UpsertExchangeRateRequest`, `mdmApi.createUom`, `mdmApi.updateUom`, `mdmApi.listExchangeRates`, and `mdmApi.upsertExchangeRate` in `frontend/src/api/client.ts`

---

## Phase 3: User Story 1 — UOM (`Đơn vị tính`) Management Tab (Priority: P1)

- [X] T006 [P] [US1] Write Vitest DOM tests for `UomTab` (loading, UOM rows with `Ngừng sử dụng` / `Đang sử dụng`, search, error `Alert`) in `frontend/src/pages/mdm/UomTab.test.tsx`
- [X] T007 [US1] Create `UomTab.tsx` (search, Create/Edit modal with `destroyOnHidden`, `Ngừng sử dụng` / `Kích hoạt lại` toggle) and mount inside `WarehousesPage.tsx` (`Kho hàng` + `Đơn vị tính (ĐVT)` tabs) in `frontend/src/pages/mdm/UomTab.tsx` and `frontend/src/pages/mdm/WarehousesPage.tsx`

---

## Phase 4: User Story 2 & 3 — Currency Rates & Read-Only Tax Reference (`CompanySetupPage`)

- [X] T008 [P] [US2] Write Vitest DOM tests for `CurrenciesTab` (currency config table `515`/`635`/`413`, exchange rates list, error `Alert`) in `frontend/src/pages/setup/CurrenciesTab.test.tsx`
- [X] T009 [P] [US3] Write Vitest DOM tests for `TaxReferenceTab` (read-only `KCT/0%/5%/8%/10%` VAT + `01/GTGT` indicators + PIT brackets) in `frontend/src/pages/setup/TaxReferenceTab.test.tsx`
- [X] T010 [US2] Implement `CurrenciesTab.tsx` (currency summary + daily exchange rates table + `BigInt`-validated upsert modal) in `frontend/src/pages/setup/CurrenciesTab.tsx`
- [X] T011 [US3] Implement `TaxReferenceTab.tsx` (read-only VAT `01/GTGT` + PIT progressive table) in `frontend/src/pages/setup/TaxReferenceTab.tsx`
- [X] T012 [US2] [US3] Upgrade `CompanySetupPage.tsx` to 3-tab Setup Hub (`Thông tin & Chế độ`, `Loại tiền & Tỷ giá`, `Biểu thuế GTGT & TNCN`) and update `CompanySetupPage.test.tsx` in `frontend/src/pages/setup/CompanySetupPage.tsx` and `frontend/src/pages/setup/CompanySetupPage.test.tsx`

---

## Phase 5: User Story 4 — Admin Tax Policy Timeline Polish (`FirmSettingsPage`)

- [X] T013 [US4] Add `as_of` date filter, 3 active summary cards (`VAT_REDUCED_RATE`, `PIT_PERSONAL_DEDUCTION`, `CIT_RATE`), and `Đang hiệu lực` / `Hết hiệu lực` / `Sắp áp dụng` status tags in `frontend/src/pages/firm/FirmSettingsPage.tsx` and update `frontend/src/pages/firm/FirmSettingsPage.test.tsx`

---

## Phase 6: Verification & Sync Gate

- [X] T014 Run backend gate (`cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test` + `cargo test --test master_setup_integration -- --ignored`)
- [X] T015 Run frontend gate (`cd d:\money-flow\frontend && npm test && npm run build`), live browser verification (UOM & Company Setup verified; Firm Settings requires ADMIN login), `codegraph sync`, mark `tasks.md` `[X]`, and run `/requesting-code-review`
