---

description: "Actionable task list for Wave 10.17 — Frontend Alignment, URL Routing & Month-End Wizard"
---

# Tasks: Wave 10.17 — Frontend Alignment, URL Routing & Month-End Wizard

**Input**: Design documents from `specs/002-wave10-17-frontend/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/frontend-api-sync.md`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: User story label (`US1`, `US2`, `US3`, `US4`)

---

## Phase 1: Setup

- [ ] T001 Verify baseline frontend tests & build (`npm test` and `npm run build` in `frontend/`)

---

## Phase 2: Foundational — API Contract & Client Alignment (Blocking Prerequisites)

**Purpose**: Align `schema.d.ts` and `client.ts` with `docs/api/openapi.yaml` and `contracts/frontend-api-sync.md` before UI work.

- [ ] T002 Update `frontend/src/api/schema.d.ts` (or typed OpenAPI DTOs) with `DashboardKpisDto`, `PurchaseInvoiceRequest`, `SalesReturnRequest`, `InventoryMovementSummaryDto`, `OpenInvoiceDto`, `ArApAgingResponseDto`, `CustomerReceiptRequest.bank_account_id`, `CustomerReceiptRequest.allocations` per `specs/002-wave10-17-frontend/data-model.md`
- [ ] T003 Update `frontend/src/api/client.ts` to add `reportingApi.dashboardKpis`, `tradingApi.postSalesReturn`, `tradingApi.postPurchaseInvoice`, `treasuryApi.listOpenInvoices`, `treasuryApi.arApAging`, `setupApi.closeFiscalYear`, and fix `inventoryApi.listMovements` to call `GET /api/v1/trading/movements` per `contracts/frontend-api-sync.md`
- [ ] T004 Update `frontend/src/api/tradingClient.test.ts` to assert all new client methods, URLs, and decimal-string payloads

**Checkpoint**: `npm test -- src/api/` passes.

---

## Phase 3: User Story 1 — Live Dashboard KPIs, URL Routing & 409-Free Client Switch (Priority: P1) 🎯 MVP

**Goal**: Show live GL KPIs on `Bàn làm việc`, enable bookmarkable URL routing (`react-router-dom`), and eliminate header dropdown `409` on client switch.

**Independent Test**: `WorkspacePage.test.tsx` asserts live KPIs, error `Alert` (no `0 đ` fallback), URL path sync, and `cancelQueries()` in `switchMutation.onMutate`.

- [ ] T005 [US1] Wrap app root in `BrowserRouter` in `frontend/src/App.tsx`
- [ ] T006 [US1] Update `frontend/src/pages/WorkspacePage.tsx`:
  - Fetch `reportingApi.dashboardKpis()` for `ACC-DASH-001` (render `<Statistic formatter={(v) => String(v)} />` on success, `<Alert type="error" />` on error—never hardcoded `0 đ`).
  - Add bi-directional `ROUTE_PATHS: Record<RouteKey, string>` synced with `useLocation` / `useNavigate` (`F5` preserves active route).
  - Add `onMutate: async () => { await queryClient.cancelQueries(); }` on `switchMutation` so concurrent `periods` queries do not fire with stale `X-Client-Context`.
- [ ] T007 [US1] Expand `frontend/src/pages/WorkspacePage.test.tsx` with DOM tests for live KPIs, KPI error `Alert`, and URL route mapping

**Checkpoint**: `WorkspacePage.test.tsx` passes.

---

## Phase 4: User Story 2 — Trading Workflows & Inventory Movements List (Priority: P2)

**Goal**: Align `InventoryListPage`, upgrade `PurchaseFormPage` to multi-line + VAS 02 freight, and add `SalesReturnFormPage` (`521`).

- [ ] T008 [P] [US2] Update `frontend/src/pages/inventory/InventoryListPage.tsx` (and test) to render `InventoryMovementSummaryDto` columns (`movement_date`, `movement_type`, `warehouse_name`, `item_sku`, `qty`, `unit_cost`, `total_value`, `voucher_number`, `status`) from `GET /api/v1/trading/movements`
- [ ] T009 [P] [US2] Upgrade `frontend/src/pages/trading/PurchaseFormPage.tsx` to support `1..N` item lines + invoice-level `freight_cost` using `parseDecimalScaled` (`BigInt`) preview and `tradingApi.postPurchaseInvoice`
- [ ] T010 [P] [US2] Create `frontend/src/pages/trading/SalesReturnFormPage.tsx` (`Hàng bán bị trả lại — 521`) calling `POST /api/v1/trading/sales-returns`, wired into `AppShell.tsx` (`ACC-SAL-003`) & `WorkspacePage.tsx` (`/sales-returns`)
- [ ] T011 [US2] Update `frontend/src/pages/trading/TradingForms.test.tsx` covering multi-line purchase invoice and sales return `521` DOM/validation states

**Checkpoint**: Trading & Inventory Vitest suites pass.

---

## Phase 5: User Story 3 — Treasury Bank Account GL & AR/AP Clearing + Aging (Priority: P3)

**Goal**: Add `bank_account_id` selector + open-invoice clearing to `CashBankFormPage`, and add Tuổi nợ (`aging`) tab to `ArApSummaryPage`.

- [ ] T012 [P] [US3] Update `frontend/src/pages/cash/CashBankFormPage.tsx` to add `bank_account_id` selector (`mdmApi.listBankAccounts`) and open-invoice clearing table (`treasuryApi.listOpenInvoices`) with scaled `BigInt` allocation validation
- [ ] T013 [P] [US3] Update `frontend/src/pages/reporting/ArApSummaryPage.tsx` to add **Tuổi nợ (`0–30`, `31–60`, `61–90`, `>90`, `Chưa đối trừ`, `Tổng công nợ`)** tab backed by `treasuryApi.arApAging`
- [ ] T014 [US3] Update `frontend/src/pages/cash/CashBankFormPage.test.tsx` and `frontend/src/pages/reporting/ArApSummaryPage.test.tsx`

**Checkpoint**: Cash/Bank & AR/AP Vitest suites pass.

---

## Phase 6: User Story 4 — 4-Step Month-End Wizard & Fiscal-Year Close UI (Priority: P4)

**Goal**: Guide month-end closing in 4 strict steps + Fiscal-Year Close (`4212 → 4211`) in `PeriodClosePage`.

- [ ] T015 [US4] Update `frontend/src/pages/gl/PeriodClosePage.tsx` to render the 4-step statutory wizard (`1. Tính giá BQGQ` → `2. Khấu trừ GTGT` → `3. Kết chuyển lãi lỗ 911→4212` → `4. Khóa sổ kỳ`) + Fiscal-Year Close (`POST /api/v1/accounting/fiscal-years/{year}/close`) button with `Popconfirm`
- [ ] T016 [US4] Update `frontend/src/pages/gl/PeriodClosePage.test.tsx` covering 4-step wizard states and fiscal-year close UI

**Checkpoint**: `PeriodClosePage.test.tsx` passes.

---

## Phase 7: Final Verification & E2E Evidence

- [ ] T017 Run `npm test` and `npm run build` in `frontend/` (0 errors)
- [ ] T018 Run `/requesting-code-review`, start `npm run dev:all`, run `/browser` E2E verification across all updated screens (capturing screenshot evidence), then stop `dev:all`
