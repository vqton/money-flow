# Implementation Plan: Wave 10.17 — Frontend Alignment, URL Routing & Month-End Wizard

**Branch**: `002-wave10-17-frontend` (working on `main`) | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

## Summary

Align `frontend/` with all completed Wave 10.15–10.16b backend capabilities:
1. **API Client & Types (`schema.d.ts`, `client.ts`)**: Sync OpenAPI types and add `dashboardKpis`, `postSalesReturn`, `postPurchaseInvoice`, `tradingApi.listMovements` (`/api/v1/trading/movements`), `treasuryApi.listOpenInvoices`, `treasuryApi.arApAging`, `bank_account_id` on receipts/payments, and `setupApi.closeFiscalYear`.
2. **Workspace, Routing & KPIs (`WorkspacePage.tsx`, `AppShell.tsx`)**: Replace hardcoded `0 đ` KPIs with live `GET /api/v1/reports/dashboard-kpis` (`Alert` on error), add URL routing (`react-router-dom` or `BrowserRouter` syncing `RouteKey <-> pathname` so `F5`/Back work), and cancel in-flight queries in `switchMutation.onMutate` to eliminate the header dropdown `409` race on `periods`.
3. **Trading & Inventory (`SalesReturnFormPage.tsx`, `PurchaseFormPage.tsx`, `InventoryListPage.tsx`)**: Add Sales Return `521` form, upgrade Purchase Form to multi-line + VAS 02 freight preview, and point `InventoryListPage` to `GET /api/v1/trading/movements`.
4. **Treasury & AR/AP (`CashBankFormPage.tsx`, `ArApSummaryPage.tsx`)**: Add `bank_account_id` selector + open-invoice clearing table on `CashBankFormPage`, and add **Tuổi nợ (`0–30`, `31–60`, `61–90`, `>90` + unapplied)** tab on `ArApSummaryPage`.
5. **Month-End Wizard & Year-End Close (`PeriodClosePage.tsx`)**: Guide the 4 statutory steps in strict order (`Tính giá xuất kho BQGQ` -> `Khấu trừ GTGT` -> `Kết chuyển lãi lỗ 911→4212` -> `Khóa sổ kỳ`) + Fiscal-Year Close (`4212 → 4211`) section.

## Technical Context

**Language/Version**: TypeScript 5.7, React 19  
**Primary Dependencies**: Ant Design 5 (`vi_VN`), TanStack Query 5, `react-router-dom` 7, Vite 6  
**Storage**: Client-side query cache only (`queryClient`); backend PostgreSQL via `/api/v1/*`  
**Testing**: Vitest 3 (`renderToStaticMarkup` + `vi.mock('@tanstack/react-query')`) + `tsc -b && vite build` + `/browser` E2E  
**Target Platform**: Modern desktop browsers (served via Vite `localhost:5173` / static `dist/`)  
**Project Type**: React SPA (`frontend/`) consuming Rust Actix backend (`127.0.0.1:8080`)  
**Constraints**: Zero-float decimal strings + scaled `BigInt` (`NUMERIC(18,4)`); `<Statistic formatter={(v) => String(v)} />`; date-aware period lock (`resolvePostingPeriodStatus`); no silent `0 đ` / `SAMPLE_*` fallback; `queryClient.clear()` + `setExpectedClientContext` on client switch & logout.

## Constitution Check

- **I. Financial Safety & Zero-Float Guarantee:** PASS — all frontend monetary inputs/totals use decimal strings + scaled `BigInt` (`parseDecimalScaled`); backend remains sole authority for final `Decimal` calculations.
- **II. Two-Plane Tenant Isolation & Server-Derived Identity:** PASS — `X-Client-Context` synced in `switchMutation`, `AuthMe` roles derived strictly from `/api/v1/auth/me`.
- **IV. Backend-First, Contract-Driven & Test-First Delivery:** PASS — all backend endpoints (`UC-07`, `UC-08`, `UC-10`, `UC-11`, `UC-13`, `UC-14`, `trading/movements`) are already implemented and PG-verified at `faa31ad`; frontend tests use `renderToStaticMarkup` DOM assertions.
- **V. Vietnamese Statutory Fidelity:** PASS — all labels use Circular 99/2025/TT-BTC and Law 88/2015/QH13 terminology.

## Project Structure

### Documentation (this feature)

```text
specs/002-wave10-17-frontend/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
└── contracts/
    └── frontend-api-sync.md
```

### Source Code (`frontend/src/`)

```text
frontend/src/
├── App.tsx                                    # BrowserRouter wrapper
├── api/
│   ├── schema.d.ts                            # Synced with docs/api/openapi.yaml
│   ├── client.ts                              # New endpoints + trading/movements fix
│   └── tradingClient.test.ts                  # Contract tests
├── pages/
│   ├── WorkspacePage.tsx                      # Live KPIs, URL route sync, 409-free switch
│   ├── WorkspacePage.test.tsx
│   ├── trading/
│   │   ├── PurchaseFormPage.tsx               # Multi-line + VAS 02 freight
│   │   ├── SalesReturnFormPage.tsx            # UC-07 Sales Return 521
│   │   └── TradingForms.test.tsx
│   ├── inventory/
│   │   └── InventoryListPage.tsx              # GET /api/v1/trading/movements
│   ├── cash/
│   │   ├── CashBankFormPage.tsx               # UC-10 bank_account_id + UC-11 allocations
│   │   └── CashBankFormPage.test.tsx
│   ├── reporting/
│   │   ├── ArApSummaryPage.tsx                # UC-11 Tuổi nợ (Aging) tab
│   │   └── ArApSummaryPage.test.tsx
│   └── gl/
│       ├── PeriodClosePage.tsx                # 4-step wizard + Fiscal-Year Close
│       └── PeriodClosePage.test.tsx
```
