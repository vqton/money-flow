---

description: "Task list for Service Purchase Voucher (Mua dịch vụ)"
---

# Tasks: Service Purchase Voucher (Mua dịch vụ)

**Input**: Design documents from `/specs/027-service-purchase-voucher/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/service-purchase-api.md`, `quickstart.md`

**Tests**: TDD required per project `GEMINI.md` and `constitution.md` (Red -> Green -> Refactor). Write failing unit/integration/Vitest tests before implementation.

**Organization**: Tasks are grouped by user story (`US1`, `US2`, `US3`, `US4`) in priority order.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`, `US4`)

---

## Phase 1: Setup (Shared Module & Routing Skeleton)

**Purpose**: Wire module declarations and navigation route keys so backend and frontend stories can build cleanly.

- [ ] T001 [P] Declare `pub mod service_purchases;` in `src/trading/mod.rs` and register `trading::service_purchases::post_service_purchase` in `src/main.rs`
- [ ] T002 [P] Add `'ACC-PUR-004'` route key (`RouteKey`, `ROUTE_PATHS`, `BREADCRUMBS`, permissions) in `frontend/src/types/navigation.ts`, `frontend/src/utils/permissions.ts`, and `frontend/src/pages/WorkspacePage.tsx`

---

## Phase 2: Foundational (DTOs, Validation & API Client Types)

**Purpose**: Define exact `Decimal` request/response types and pure validation helpers shared across all service purchase stories.

**⚠️ CRITICAL**: No user story work can begin until this phase is complete.

- [ ] T003 Define `ServicePaymentMode`, `ServicePurchaseLineInput` (`data-model.md` `ServicePurchaseLineInput.amount > 0`, `vat_rate`, `debit_account_code`, `vat_amount`), and `ServicePurchaseRequest` (`data-model.md` `ServicePurchaseRequest.supplier_id`, `posting_date`, `payment_mode`, `idempotency_key`, `lines.len() >= 1`) in `src/trading/service_purchases.rs`
- [ ] T004 [P] Add `ServicePurchaseLinePayload`, `ServicePurchasePayload`, `ServicePurchaseResult`, and `tradingApi.postServicePurchase` in `frontend/src/api/client.ts`

**Checkpoint**: Foundation ready — user story implementation can now begin.

---

## Phase 3: User Story 1 - Record Unpaid Service Vendor Bill (Priority: P1) 🎯 MVP

**Goal**: Post unpaid service purchases (`CREDIT`) atomically into `vouchers`, `voucher_lines` (`Dr Expense/Prepaid + 1331 / Cr 331`), `ar_ap_ledger` (`SUPPLIER`, `INCREASE`), `EInvoiceMeta`, and `audit_logs`, and expose the 3-tab `ServicePurchaseFormPage` UI.

**Independent Test**: Post an unpaid `CREDIT` service bill via `POST /api/v1/trading/service-purchases` and verify `GL 331` + `ar_ap_ledger` `INCREASE` + `EInvoiceMeta` (`01/GTGT`), then verify `ServicePurchaseFormPage` renders and calculates scaled `BigInt` totals without floats.

### Tests for User Story 1 (TDD — Write FIRST, ensure they FAIL)

- [ ] T005 [P] [US1] Write unit tests for `build_service_purchase_lines` and `compute_service_line_vat` (exact `Decimal` rounding, `KCT`/`0%`/`5%`/`8%`/`10%`, multi-line aggregation, reject `amount <= 0` / empty `lines` / invalid `vat_rate`) in `src/trading/service_purchases.rs`
- [ ] T006 [P] [US1] Write HTTP contract tests (`401` unauthenticated, `201 Created` on `CREDIT` posting with `ar_ap_ledger` `INCREASE` + `open-invoices` visibility, `404` missing supplier, `422` invalid account/non-detail account) in `tests/http_smoke.rs`
- [ ] T007 [P] [US1] Write Vitest DOM behavioral tests for `ServicePurchaseFormPage` (loading, error `Alert` on supplier/account query failure, empty/default state, scaled `BigInt` line VAT & grand total preview) in `frontend/src/pages/trading/TradingForms.test.tsx`

### Implementation for User Story 1

- [ ] T008 [US1] Implement `post_service_purchase` handler (`ActiveClient::resolve`, `ensure_open_period`, active `SUPPLIER` check, `accounts.is_detail = true` check, `post_voucher_with_einvoice_in_tx`, `ar_ap_ledger` `INCREASE` insert, `audit_logs` `SERVICE_PURCHASE`) in `src/trading/service_purchases.rs`
- [ ] T009 [US1] Implement `ServicePurchaseFormPage.tsx` (3-tab MISA AMIS / FAST Business layout: Tab 1 `Hạch toán dịch vụ`, Tab 2 `Hóa đơn GTGT & XML HĐĐT`, Tab 3 `Diễn giải & Tham chiếu`, `BigInt` decimal validation, `ActivePeriod` date-aware lock, `queryClient` invalidation) in `frontend/src/pages/trading/ServicePurchaseFormPage.tsx`
- [ ] T010 [US1] Wire `ACC-PUR-004` sidebar menu item (`Mua dịch vụ`) and `<ServicePurchaseFormPage key={activeCompanyId ?? 'none'} ... />` in `frontend/src/pages/WorkspacePage.tsx`

**Checkpoint**: User Story 1 (`CREDIT` unpaid service bill end-to-end) is functional and independently testable.

---

## Phase 4: User Story 2 - Import Decree 123 / TT78 XML E-Invoice (Priority: P2)

**Goal**: Auto-fill supplier (matched by MST), invoice header metadata, service lines, and VAT rates from an uploaded Decree 123 / TT78 XML e-invoice on `ServicePurchaseFormPage`.

**Independent Test**: Upload/parse an `INPUT` XML e-invoice in `ServicePurchaseFormPage` and verify matched supplier, invoice serial/no/date, and service line amounts populate with `BigInt`-safe strings; unmatched MST surfaces a clear warning.

### Tests for User Story 2

- [ ] T011 [P] [US2] Add Vitest test verifying XML e-invoice import helper/mapping populates header invoice metadata and service lines (`ServicePurchaseLineDraft`) in `frontend/src/pages/trading/TradingForms.test.tsx`

### Implementation for User Story 2

- [ ] T012 [US2] Wire `tradingApi.parseEInvoice('INPUT', xml)` button and auto-fill handler (matching `supplier_id`, populating `invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`, and service lines with default `6422` account + unmatched-MST warning) in `frontend/src/pages/trading/ServicePurchaseFormPage.tsx`

---

## Phase 5: User Story 3 - Immediately Paid Service Purchase (`CASH` / `BANK`) (Priority: P2)

**Goal**: Support `payment_mode = "CASH"` (`1111`) and `"BANK"` (`1121`) on `ServicePurchaseFormPage` and `post_service_purchase` without creating unpaid `ar_ap_ledger` open items.

**Independent Test**: Post a `CASH` (`1111`) and `BANK` (`1121`) service purchase and verify GL credits `1111`/`1121`, `ar_ap_ledger` has 0 rows for the voucher, and `ap_open_amount == "0"`.

### Tests for User Story 3

- [ ] T013 [P] [US3] Add HTTP contract test for `CASH` (`1111`) and `BANK` (`1121`) service purchases verifying GL credit account and `0` `ar_ap_ledger` rows in `tests/http_smoke.rs`
- [ ] T014 [P] [US3] Add Vitest test verifying `ServicePurchaseFormPage` payment mode toggle (`CREDIT` vs `CASH` vs `BANK`) and cash/bank account selector rendering in `frontend/src/pages/trading/TradingForms.test.tsx`

### Implementation for User Story 3

- [ ] T015 [US3] Support `CASH`/`BANK` `cash_account_code` validation and conditional `ar_ap_ledger` skip in `src/trading/service_purchases.rs`
- [ ] T016 [US3] Add payment mode selector (`Chưa thanh toán (331)` / `Tiền mặt (1111)` / `Chuyển khoản (1121)`) and cash/bank account dropdown in `frontend/src/pages/trading/ServicePurchaseFormPage.tsx`

---

## Phase 6: User Story 4 - Idempotency, Period Lock & Non-Destructive Reversal (Priority: P3)

**Goal**: Guarantee `200 OK` idempotent replay (even after period close), `409 Conflict` on payload mismatch, `422 PERIOD_CLOSED` on closed-period new postings, and clean `void_voucher` reversal (`FULL_REVERSAL`) of unallocated service bills.

**Independent Test**: Replay identical `idempotency_key` after period close (`200 OK`, `COUNT(*) == 1`), replay modified payload (`409`), post in closed period (`422`), and void an unallocated service purchase (`POST /api/v1/accounting/vouchers/{id}/void`).

### Tests & Implementation for User Story 4

- [ ] T017 [US4] Write HTTP contract tests for idempotent replay (`201 -> 200` including after period close), `409 Conflict` on mismatched payload, `422 PERIOD_CLOSED`, and `void_voucher` reversal (plus `ACTIVE_ALLOCATION_EXISTS` block after AP settlement) in `tests/http_smoke.rs`
- [ ] T018 [US4] Verify `post_service_purchase` checks idempotency before `ensure_open_period` and handles `23505` / `idempotency_key` conflict cleanly in `src/trading/service_purchases.rs`

---

## Phase 7: Polish, Verification & Review Gate

**Purpose**: Full backend + frontend verification, code review, live browser E2E evidence, and `codegraph sync`.

- [ ] T019 Run sequential Rust gate (`cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo test --test http_smoke -- --ignored` if PG is running)
- [ ] T020 Run frontend gate (`npm test` and `npm run build` in `frontend/`)
- [ ] T021 Run `/requesting-code-review` and resolve any findings
- [ ] T022 Run live browser verification via `browser` subagent on `/service-purchases/new` and capture screenshot evidence
- [ ] T023 Run `codegraph sync` and update `README.md` if applicable

---

## Dependencies & Execution Order

- **Phase 1 & Phase 2**: Must finish before US1–US4.
- **US1 (P1)**: MVP — delivers full unpaid `CREDIT` (`331`) service purchase backend + UI.
- **US2 (P2)** & **US3 (P2)**: Depend on US1 UI & handler; can be implemented sequentially or in parallel across backend (`T015`) and frontend (`T012`, `T016`).
- **US4 (P3)**: Verifies idempotency, period lock, and `void_voucher` integration on top of `post_service_purchase`.
- **Phase 7**: Final verification gate after all stories pass.
