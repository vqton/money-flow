---

description: "Task list for AR Hub, Customer Aging Drawer & FIFO Receipt Clearing"
---

# Tasks: AR Hub, Customer Aging Drawer & FIFO Receipt Clearing

**Input**: Design documents from `/specs/031-ar-misa-fast-ux/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/ar-ui-contract.md`, `quickstart.md`

**Tests**: Vitest DOM behavioral tests (`renderToStaticMarkup` + mocked React Query) are included per repository Constitution Principle IV and `GEMINI.md`.

**Organization**: Tasks are grouped by user story (`US1` P1, `US3` P1, `US2` P2 — ordered so core MVP AR Hub + FIFO Receipt ship first, then Customer AR Drawer).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`)
- Exact file paths included in every task

---

## Phase 1: Setup & Shared Types

**Purpose**: Define shared AR view models and pure `BigInt` helpers used across all AR stories

- [X] T001 [P] Create shared AR view-model types (`ArKpiSummary`, `CustomerArRow`, `OpenInvoiceRow`, `ArReceiptDraft` per `data-model.md`) and `BigInt` KPI/FIFO helpers (`computeArKpiSummary`, `computeFifoAllocations`) in `frontend/src/pages/reporting/arHelpers.ts`
- [X] T002 [P] Add unit tests for `computeArKpiSummary` and `computeFifoAllocations` (zero-float `BigInt` exactness, chronological order, overpayment remainder, FX open amount) in `frontend/src/pages/reporting/arHelpers.test.ts`

**Checkpoint**: Pure `BigInt` KPI and FIFO helpers verified independently before UI wiring

---

## Phase 2: User Story 1 - Monitor AR KPIs, Customer Aging, and Open Invoices (Priority: P1) 🎯 MVP

**Goal**: Upgrade `ArApSummaryPage.tsx` (`ACC-ARAP-001`) with 4 AR KPI cards, cut-off date + customer search + Excel export, and 4 tabs (`Phải thu theo Khách hàng (131)`, `Hóa đơn chưa thu`, `Tuổi nợ 131/331`, `Phải trả (331)`).

**Independent Test**: Render `ArApSummaryPage` with mocked queries for loading, populated AR/open-invoice data, empty state, and error alert; verify KPI totals, search filtering, and `Thu tiền` trigger.

### Tests for User Story 1

- [X] T003 [US1] Write/update Vitest DOM behavioral tests (loading, 4 KPI cards, `Hóa đơn chưa thu` tab, search filter, empty, error `Alert`) in `frontend/src/pages/reporting/ArApSummaryPage.test.tsx`

### Implementation for User Story 1

- [X] T004 [US1] Upgrade `ArApSummaryPage` with 4 KPI cards (`ArKpiSummary.totalReceivable`, `ArKpiSummary.current0To30`, `ArKpiSummary.overdueOver30`, `ArKpiSummary.unappliedCredits` per `data-model.md`), `Ngày chốt` + search toolbar (`flexWrap: 'wrap'`), and GL reconciliation alerts in `frontend/src/pages/reporting/ArApSummaryPage.tsx`
- [X] T005 [US1] Implement `Phải thu theo Khách hàng (131)` tab (`CustomerArRow._rowKey`, `CustomerArRow.bucket0To30`, `CustomerArRow.overdueOver30`, `CustomerArRow.netBalance` per `data-model.md`) with `[Chi tiết]` and `[Thu tiền]` actions in `frontend/src/pages/reporting/ArApSummaryPage.tsx`
- [X] T006 [US1] Implement `Hóa đơn chưa thu` tab (`OpenInvoiceRow._rowKey`, `OpenInvoiceRow.voucherNumber`, `OpenInvoiceRow.postingDate`, `OpenInvoiceRow.currencyCode`, `OpenInvoiceRow.openAmount`, `OpenInvoiceRow.openForeignAmount` per `data-model.md`) with 1-click `[Thu tiền]` action in `frontend/src/pages/reporting/ArApSummaryPage.tsx`

**Checkpoint**: User Story 1 (`ArApSummaryPage`) passes Vitest and delivers full AR visibility + open-invoice list independently

---

## Phase 3: User Story 3 - Record Customer Receipt with 1-Click Pre-Fill & FIFO Auto-Clearing (Priority: P1)

**Goal**: Allow 1-click `[Thu tiền]` navigation from AR Hub / Drawer into `CashBankFormPage` (`ACC-CASH-002`) with pre-selected customer/invoice, `Cấn trừ công nợ` labels, and `[Tự động cấn trừ FIFO]` + `[Xóa cấn trừ]`.

**Independent Test**: Render `CashBankFormPage` with `initialDraft` (`ArReceiptDraft`) and multiple open invoices; verify customer/amount/invoice pre-fill, FIFO distribution, closed-period warning, and error handling.

### Tests for User Story 3

- [X] T007 [P] [US3] Write/update Vitest DOM behavioral tests (pre-filled `ArReceiptDraft`, `Cấn trừ vào hóa đơn chưa thu` section, `Tự động cấn trừ FIFO`, closed period alert, error state) in `frontend/src/pages/cash/CashBankFormPage.test.tsx`

### Implementation for User Story 3

- [X] T008 [US3] Add `initialDraft?: ArReceiptDraft | null` prop (`ArReceiptDraft.mode`, `ArReceiptDraft.partnerId`, `ArReceiptDraft.invoiceId`, `ArReceiptDraft.currencyCode`, `ArReceiptDraft.amount` per `data-model.md`) and pre-fill effect in `frontend/src/pages/cash/CashBankFormPage.tsx`
- [X] T009 [US3] Relabel invoice allocation UI to `Cấn trừ vào hóa đơn chưa thu` and add `[Tự động cấn trừ FIFO]` (using `computeFifoAllocations`) + `[Xóa cấn trừ]` buttons + unallocated advance summary in `frontend/src/pages/cash/CashBankFormPage.tsx`
- [X] T010 [US3] Wire `arReceiptDraft` state, `ArApSummaryPage.onCollectPayment`, `CashBankFormPage.initialDraft`, `key={activeClient?.company_id ?? 'none'}`, and client-switch draft reset in `frontend/src/pages/WorkspacePage.tsx`

**Checkpoint**: End-to-end 1-click collection and FIFO clearing work cleanly with zero client-switch leakage

---

## Phase 4: User Story 2 - Inspect Customer Aging & Open Invoices in a Slide-Over Drawer (Priority: P2)

**Goal**: Add `CustomerArDrawer.tsx` slide-over drawer when clicking a customer row or `[Chi tiết]` in `ArApSummaryPage.tsx`, showing aging buckets (`0-30`, `31-60`, `61-90`, `>90`), unapplied advances, open invoices, and `[Thu tiền KH này]`.

**Independent Test**: Render `CustomerArDrawer` with mocked `listOpenInvoices('CUSTOMER', id)` for loading, populated invoices, empty invoices (advance-only customer), and error states.

### Tests for User Story 2

- [X] T011 [P] [US2] Write Vitest DOM behavioral tests for `CustomerArDrawer` (aging buckets, open invoices, empty state, error `Alert`, `[Thu tiền KH này]` callback) in `frontend/src/pages/reporting/CustomerArDrawer.test.tsx`

### Implementation for User Story 2

- [X] T012 [US2] Create `CustomerArDrawer` component displaying `CustomerArRow` metadata, `PartnerAgingRowDto` buckets, `listOpenInvoices('CUSTOMER', customer.partnerId)` table, and `[Thu tiền KH này]` button in `frontend/src/pages/reporting/CustomerArDrawer.tsx`
- [X] T013 [US2] Connect `selectedCustomer` drawer state and row/`[Chi tiết]` triggers to `CustomerArDrawer` in `frontend/src/pages/reporting/ArApSummaryPage.tsx`

**Checkpoint**: All 3 user stories (AR Hub, Customer Drawer, Pre-fill + FIFO Receipt) work together seamlessly

---

## Phase 5: Polish & Verification Gate

**Purpose**: Final frontend build, test suite, live browser verification, and `codegraph sync`

- [X] T014 Run `cd d:\money-flow\frontend && npm test && npm run build` and fix any TypeScript, AntD, or Vitest issues
- [X] T015 Verify `/ar-ap` (`ACC-ARAP-001`) and `ACC-CASH-002` in live browser (`start.ps1` + `browser` subagent screenshot evidence) per `quickstart.md`
- [X] T016 Run `codegraph sync` and update `specs/031-ar-misa-fast-ux/tasks.md` checkboxes before `/requesting-code-review`

---

## Dependencies & Execution Order

- **Phase 1 (`T001`–`T002`)**: No dependencies — start first.
- **Phase 2 (`US1`, `T003`–`T006`)**: Depends on `T001`.
- **Phase 3 (`US3`, `T007`–`T010`)**: `T007`–`T009` depend on `T001`; `T010` integrates `US1` + `US3` in `WorkspacePage.tsx`.
- **Phase 4 (`US2`, `T011`–`T013`)**: `T011`–`T012` depend on `T001`; `T013` wires into `ArApSummaryPage.tsx` after `T005`.
- **Phase 5 (`T014`–`T016`)**: Depends on all previous phases.

### Parallel Opportunities

- `T001` and `T002` can be written together, followed by `T007` (`CashBankFormPage.test.tsx`) and `T011` (`CustomerArDrawer.test.tsx`) in parallel with `US1` UI work.

### Suggested MVP Scope

- **MVP**: Phase 1 + Phase 2 (`US1`) + Phase 3 (`US3`) (`T001`–`T010`) delivers full AR Hub KPIs, Open Invoices tab, and 1-click FIFO Receipt Clearing. `US2` (`CustomerArDrawer`) layers cleanly on top.
