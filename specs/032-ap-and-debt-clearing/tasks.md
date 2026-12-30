---

description: "Task list for AP Hub (331), Supplier Drawer, Payment Pre-Fill & Standalone Debt Clearing"
---

# Tasks: AP Hub (331), Supplier Drawer, Payment Pre-Fill & Standalone Debt Clearing

**Input**: Design documents from `/specs/032-ap-and-debt-clearing/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/ap-clearing-api.md`, `quickstart.md`

**Tests**: Rust unit + PG integration tests (`#[ignore]`) and Vitest DOM behavioral tests are included per Constitution Principle IV (`Backend-First, Contract-Driven & Test-First`).

**Organization**: Backend-first foundation for `US4` (`Cấn trừ công nợ`), then symmetrical AP UI (`US1`, `US3`, `US2`) and `DebtClearingTab` (`US4`).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`, `US4`)
- Exact file paths included in descriptions

---

## Phase 1: Backend Foundation & Standalone Clearing (`US4` Backend)

**Purpose**: Deliver `ar_ap_clearing_runs` migration, `GET /unapplied-credits`, `POST /clear` with idempotency, FX `515`/`635`, and live PG integration tests

- [X] T001 Create `ar_ap_clearing_runs` migration (`ar_ap_clearing_runs.idempotency_key`, `ar_ap_clearing_runs.partner_type`, `ar_ap_clearing_runs.total_cleared_vnd`, `ar_ap_clearing_runs.payload_hash` per `data-model.md`) in `migrations/client/0024_ar_ap_clearing_runs.sql`
- [X] T002 [P] [US4] Write live PG integration test (`401`, `201 -> 200` replay, `409` payload mismatch, `422` over-clear / duplicate pair, `331` advance `100M` + bill `200M` clearing) in `tests/treasury_clearing_integration.rs`
- [X] T003 [US4] Implement `UnappliedCreditDto` (`UnappliedCreditDto.unapplied_amount` per `data-model.md`) and `GET /api/v1/treasury/ar-ap/unapplied-credits` in `src/treasury/clearing.rs`
- [X] T004 [US4] Implement `ClearDebtRequest` / `ClearDebtItem` (`ClearDebtRequest.items`, `ClearDebtItem.amount` per `data-model.md`), `POST /api/v1/treasury/ar-ap/clear` (row locks, duplicate-pair `422`, `23505` idempotency rollback+re-query, FX `515`/`635` + `ensure_open_period`, `audit_logs`) and unit tests in `src/treasury/clearing.rs`
- [X] T005 [US4] Register `clearing` module and routes in `src/treasury/mod.rs` and run `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`

**Checkpoint**: Backend AP + standalone clearing endpoints verified and passing Rust tests

---

## Phase 2: Shared Frontend Contracts & Helpers

**Purpose**: Extend `client.ts` and generalize `arHelpers.ts` for both `CUSTOMER` (`131`) and `SUPPLIER` (`331`)

- [X] T006 [P] Add `UnappliedCreditDto`, `ClearDebtPayload`, `ClearDebtResult`, `treasuryApi.listUnappliedCredits`, and `treasuryApi.clearDebt` in `frontend/src/api/client.ts`
- [X] T007 [P] Generalize `arHelpers.ts` (`SettlementDraft.mode` `'AR_RECEIPT' | 'AP_PAYMENT'` per `data-model.md`, `buildPartnerArApRows`, `computeClearingFifo`) and add unit tests in `frontend/src/pages/reporting/arHelpers.ts` and `frontend/src/pages/reporting/arHelpers.test.ts`

**Checkpoint**: Shared frontend API client and `BigInt` helpers ready for all stories

---

## Phase 3: User Story 1 & 3 — AP Hub (`331`), Unpaid Bills & Payment Pre-Fill (Priority: P1) 🎯 MVP

**Goal**: Symmetrical AP (`331`) 4 KPIs, `Phải trả người bán (331)` with `[Chi tiết]` + `[Trả tiền]`, `Hóa đơn mua chưa trả` tab, and pre-filled `AP_PAYMENT` in `CashBankFormPage`.

- [X] T008 [P] [US1] Add Vitest tests for AP 4 KPIs and `Hóa đơn mua chưa trả` tab (loading, populated, empty, error) in `frontend/src/pages/reporting/ArApSummaryPage.test.tsx`
- [X] T009 [P] [US3] Add Vitest test for `AP_PAYMENT` `SettlementDraft` pre-fill + FIFO clearing in `frontend/src/pages/cash/CashBankFormPage.test.tsx`
- [X] T010 [US1] Upgrade `Phải trả người bán (331)` with 4 AP KPIs (`Tổng phải trả 331`, `Trong hạn 0–30 ngày`, `Quá hạn > 30 ngày`, `Trả trước NCC chưa cấn trừ`), `[Chi tiết]` + `[Trả tiền]`, and `Hóa đơn mua chưa trả` tab in `frontend/src/pages/reporting/ArApSummaryPage.tsx`
- [X] T011 [US3] Generalize `CashBankFormPage` (`initialDraft?: SettlementDraft | null` per `data-model.md` supporting `'AP_PAYMENT'` + `'AR_RECEIPT'`) and wire `WorkspacePage` (`setSettlementDraft` + reset on client switch/logout) in `frontend/src/pages/cash/CashBankFormPage.tsx` and `frontend/src/pages/WorkspacePage.tsx`

**Checkpoint**: AP Hub (`331`) and 1-click `AP_PAYMENT` pre-fill work end-to-end

---

## Phase 4: User Story 2 — Generalized Partner Drawer for `131` & `331` (Priority: P2)

**Goal**: Replace `CustomerArDrawer` with `PartnerArApDrawer` supporting both `CUSTOMER` (`131`) and `SUPPLIER` (`331`).

- [X] T012 [P] [US2] Update drawer Vitest DOM tests to cover both `CUSTOMER` (`Thu tiền KH này`) and `SUPPLIER` (`Trả tiền NCC này`) in `frontend/src/pages/reporting/PartnerArApDrawer.test.tsx`
- [X] T013 [US2] Generalize `CustomerArDrawer.tsx` into `PartnerArApDrawer.tsx` (`partnerType: 'CUSTOMER' | 'SUPPLIER'`) and wire supplier drawer state in `frontend/src/pages/reporting/PartnerArApDrawer.tsx` and `frontend/src/pages/reporting/ArApSummaryPage.tsx`

**Checkpoint**: Both customer (`131`) and supplier (`331`) slide-over drawers work in context

---

## Phase 5: User Story 4 — Standalone `Cấn trừ công nợ` UI (`131` & `331`) (Priority: P1)

**Goal**: Add `Cấn trừ công nợ` tab in `ArApSummaryPage` allowing accountants to pair unapplied advances/returns (`DECREASE`) to open invoices (`INCREASE`) for `131` or `331`.

- [X] T014 [P] [US4] Write Vitest DOM tests for `DebtClearingTab` (loading, unapplied credits + open invoices pairing, error `Alert`, empty state) in `frontend/src/pages/reporting/DebtClearingTab.test.tsx`
- [X] T015 [US4] Implement `DebtClearingTab.tsx` (`partnerType` `131`/`331`, `partnerId`, `clearingDate`, dual tables for unapplied credits + open invoices, `[Tự động cấn trừ FIFO]`, `[Xác nhận cấn trừ]`) in `frontend/src/pages/reporting/DebtClearingTab.tsx`
- [X] T016 [US4] Mount `DebtClearingTab` as `Cấn trừ công nợ` tab inside `frontend/src/pages/reporting/ArApSummaryPage.tsx`

**Checkpoint**: Full standalone `Cấn trừ công nợ` (`131` & `331`) functional end-to-end

---

## Phase 6: Polish & Verification Gate

- [X] T017 Run backend gate (`cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test` + `cargo test --test treasury_clearing_integration -- --ignored`)
- [X] T018 Run frontend gate (`cd d:\money-flow\frontend && npm test && npm run build`) and live browser verification of `/ar-ap` (`331` + `Cấn trừ công nợ`)
- [X] T019 Run `codegraph sync`, update `README.md` if needed, mark `tasks.md` `[X]`, and run `/requesting-code-review`

---

## Dependencies & Execution Order

- **Phase 1 (`T001`–`T005`)**: Backend-first — blocks Phase 5 (`US4` UI) and live PG verification.
- **Phase 2 (`T006`–`T007`)**: Depends on `T003`–`T004` DTO shapes; `T006` and `T007` run in parallel.
- **Phase 3 (`T008`–`T011`)**: Depends on `T007`; `T008` + `T009` tests can run in parallel.
- **Phase 4 (`T012`–`T013`)**: Depends on `T007` & `T010`.
- **Phase 5 (`T014`–`T016`)**: Depends on `T005`, `T006`, `T007`.
- **Phase 6 (`T017`–`T019`)**: Final sequential verification gate.
