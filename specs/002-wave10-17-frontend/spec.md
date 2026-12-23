# Feature Specification: Wave 10.17 — Frontend Alignment, URL Routing & Month-End Wizard

**Feature Branch**: `main`

**Created**: 2026-12-23

**Status**: Draft

**Input**: User description: "Wave 10.17 — Frontend alignment for UC-07 (Sales Return 521), UC-08 (Multi-line Purchase Invoice + VAS 02 freight), UC-10 (Bank Account selector), UC-11 (AR/AP Invoice Clearing & Aging), UC-13 (Live Dashboard KPIs + client-switch 409 fix), UC-14 (Fiscal-Year Close UI), UC-15 (URL Routing & 4-Step Month-End Closing Wizard), and `/api/v1/trading/movements` list alignment."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Live Dashboard KPIs, URL Routing & Client-Switch Stability (UC-13, UC-15) (Priority: P1)

An accountant logging in or switching clients sees real GL control balances (`111/112`, `131`, `331`, `156`) on `Bàn làm việc` (never hardcoded `0 đ`), can bookmark/refresh (`F5`) any screen via real URL routes (`/vouchers`, `/sales`, `/period-close`, etc.), and can switch clients from the header dropdown without triggering a concurrent `409 Conflict` on `/api/v1/accounting/periods`.

**Independent Test**: Render `WorkspacePage` with mocked `dashboard-kpis` (`cash_and_bank`, `ar_total`, `ap_total`, `inventory_total`) and error states (renders `Alert`, no `0 đ` fallback); test URL path <-> `RouteKey` mapping and `F5` restoration; verify `switchClient` awaits `cancelQueries()` + `clear()` before `periods` refetches.

---

### User Story 2 - Trading Workflows: Sales Return (UC-07), Multi-Line Purchase Invoice (UC-08) & Inventory Movements List (Priority: P2)

An accountant can:
1. Post a **Sales Return (`Hàng bán bị trả lại` — 521)** (`POST /api/v1/trading/sales-returns`) selecting an eligible original sale movement (`ISSUE`), returning `<=` remaining returnable quantity.
2. Post a **Multi-line Purchase Invoice** (`POST /api/v1/trading/purchase-invoices`) with `1..N` item lines and invoice-level `freight_cost` (showing VAS 02 proportional allocation preview using scaled `BigInt`, while backend computes authoritative `Decimal` amounts).
3. View **Kho > Nhập / Xuất / Chuyển** (`InventoryListPage`) backed by `GET /api/v1/trading/movements` (fixing the `404 Not Found` on `/api/v1/accounting/inventory`).

**Independent Test**: Vitest DOM tests (`renderToStaticMarkup`) for `SalesReturnFormPage`, `PurchaseFormPage` (multi-line), and `InventoryListPage` (loading, populated, empty, error `Alert`).

---

### User Story 3 - Treasury & AR/AP Clearing, Aging & Bank Account GL (UC-10, UC-11) (Priority: P3)

An accountant recording a receipt or payment (`CashBankFormPage`) can select a configured company bank account (`bank_account_id`), optionally tick unpaid invoices from `GET /api/v1/treasury/ar-ap/open-invoices`, allocate exact decimal amounts (`<=` open amount), and inspect **Tuổi nợ (`0–30`, `31–60`, `61–90`, `>90` + unapplied credits)** on `ArApSummaryPage` via `GET /api/v1/treasury/ar-ap/aging`.

**Independent Test**: Vitest DOM tests for `CashBankFormPage` (`bank_account_id` + `allocations`) and `ArApSummaryPage` (aging table + reconciliation).

---

### User Story 4 - 4-Step Month-End Closing Wizard & Fiscal-Year Close UI (UC-14, UC-15) (Priority: P4)

`PeriodClosePage` guides the accountant through the 4 statutory steps in strict sequence:
1. `Tính giá xuất kho BQGQ` (`POST /api/v1/trading/recalculate-cost`)
2. `Khấu trừ thuế GTGT (3331 → 1331)` (`POST /api/v1/accounting/periods/{code}/vat-netting`)
3. `Kết chuyển lãi lỗ (911 → 4212)` (`POST /api/v1/accounting/periods/{code}/closing-entries`)
4. `Khóa sổ kỳ kế toán` (`POST /api/v1/accounting/periods/{code}/close`)
plus **Khóa sổ Năm tài chính (`4212 → 4211`)** (`POST /api/v1/accounting/fiscal-years/{year}/close`) when all periods in the fiscal year are closed.

**Independent Test**: Vitest DOM tests for `PeriodClosePage` verifying step order, disabled states when `blocking_count > 0`, and fiscal-year close action.

## Requirements *(mandatory)*

- **FR-001**: Regenerate/update `frontend/src/api/schema.d.ts` and `frontend/src/api/client.ts` to match `docs/api/openapi.yaml` (`dashboard-kpis`, `sales-returns`, `purchase-invoices`, `trading/movements`, `ar-ap/open-invoices`, `ar-ap/aging`, `bank_account_id`, `fiscal-years/{year}/close`).
- **FR-002**: All monetary inputs and totals in TypeScript MUST use decimal strings + scaled `BigInt` (`NUMERIC(18,4)`) — never JS `number` (`Number`, `parseFloat`, `InputNumber` without `stringMode`).
- **FR-003**: Never fall back to hardcoded `0 đ` or `SAMPLE_*` arrays on `useQuery` failure; display an AntD `Alert`.
- **FR-004**: Derive UI period-lock state from the transaction's `postingDate` (`start_date <= postingDate <= end_date`), never from header `activePeriod`.
- **FR-005**: Wrap client switch & logout in `try/finally` with `await queryClient.cancelQueries()`, `queryClient.clear()`, and `setExpectedClientContext(...)` before refetching client-scoped queries (eliminating header `409` race).
- **FR-006**: `npm test` (Vitest) and `npm run build` (`tsc -b && vite build`) MUST pass 100%, followed by live `/browser` E2E verification with screenshot evidence.

## Success Criteria *(mandatory)*

- **SC-001**: `npm test` and `npm run build` pass with 0 errors.
- **SC-002**: `/browser` E2E verifies `Bàn làm việc` live KPIs, `Kho > Nhập / Xuất / Chuyển` (`200 OK`), header client switch (no `409`), URL routing (`F5` reload), and new Wave 10.17 views.
