# Implementation Plan: AR Hub, Customer Aging Drawer & FIFO Receipt Clearing

**Branch**: `031-ar-misa-fast-ux` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/031-ar-misa-fast-ux/spec.md)
**Input**: Feature specification from `specs/031-ar-misa-fast-ux/spec.md`

## Summary

Upgrade `ArApSummaryPage.tsx` (`ACC-ARAP-001`, `/ar-ap`) and `CashBankFormPage.tsx` (`ACC-CASH-002`) with a hybrid MISA AMIS + FAST Business AR experience using the Vietnamese terminology `Cấn trừ công nợ`:
- **AR Hub (`ArApSummaryPage.tsx`)**: 4 `BigInt`-computed KPI cards (`Tổng phải thu 131`, `Trong hạn 0-30 ngày`, `Quá hạn >30 ngày`, `Tiền ứng trước chưa cấn trừ`), cut-off date + customer search + Excel export, and 4 tabs (`Phải thu theo Khách hàng (131)`, `Hóa đơn chưa thu`, `Tuổi nợ 131/331`, `Phải trả (331)`).
- **Customer AR Detail Drawer (`CustomerArDrawer.tsx`)**: Slide-over drawer on customer row / `Chi tiết` click displaying aging buckets (`0-30`, `31-60`, `61-90`, `>90` days), unapplied advances, net balance, customer open invoices, and 1-click `Thu tiền KH này`.
- **Receipt Pre-fill & FIFO Clearing (`CashBankFormPage.tsx` + `WorkspacePage.tsx`)**: Accept optional `initialDraft` (`mode`, `partnerId`, `invoiceId`, `currencyCode`, `amount`) when navigated from AR Hub / Drawer, relabel allocation section to `Cấn trừ vào hóa đơn chưa thu`, and add `Tự động cấn trừ FIFO` + `Xóa cấn trừ` using `BigInt` scaled decimal arithmetic.

Zero backend changes are required; all data comes from existing `reportingApi.arApSummary()`, `treasuryApi.arApAging()`, `treasuryApi.listOpenInvoices()`, `mdmApi.listCustomers()`, and `treasuryApi.recordArReceipt()`.

## Technical Context

**Language/Version**: TypeScript 5.x + React 19 (Vite 6)  
**Primary Dependencies**: Ant Design 5 (`vi_VN`), TanStack Query (`@tanstack/react-query`), Vitest (`renderToStaticMarkup`)  
**Storage**: N/A (consumes existing PostgreSQL-backed Actix Web REST APIs via `src/api/client.ts`)  
**Testing**: Vitest (`cd frontend && npm test`) + TypeScript/Vite build (`npm run build`)  
**Target Platform**: Web SPA (`frontend/`)  
**Project Type**: Frontend feature slice in `money-flow`  
**Performance Goals**: Instant client-side filtering & `BigInt` FIFO allocation (<16ms for 100+ open invoices)  
**Constraints**: Zero JS floating-point (`number`/`parseFloat`/`Number`) for monetary sums/KPIs/allocations; `key={activeClient?.company_id ?? 'none'}` on client-scoped stateful pages; precomputed `_rowKey`; `flexWrap: 'wrap'` on `<Card>` headers; no silent `SAMPLE_*` fallback on query error  
**Scale/Scope**: 3 modified frontend files (`ArApSummaryPage.tsx`, `CashBankFormPage.tsx`, `WorkspacePage.tsx`), 1 new drawer component (`CustomerArDrawer.tsx`), and updated Vitest behavioral tests

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|---|---|---|
| I. Financial Safety & Zero-Float Guarantee | PASS | All KPI sums, drawer totals, and FIFO allocations use `parseDecimalScaled` / `formatScaledDecimal` (`BigInt` 10,000 scale). |
| II. Two-Plane Tenant Isolation & Server-Derived Identity | PASS | Uses `ActiveClient`-scoped APIs; mounts `ArApSummaryPage` and `CashBankFormPage` with `key={activeClient?.company_id ?? 'none'}` and clears pre-fill draft on client switch. |
| III. Unified Modular Monolith & Explicit Ownership | PASS | No backend changes; consumes existing `treasury` and `reporting` endpoints cleanly. |
| IV. Backend-First, Contract-Driven & Test-First Delivery | PASS | Backend endpoints (`open-invoices`, `aging`, `ar-ap/summary`, `customer-receipts`) already exist and are verified; frontend adds DOM behavioral tests (`loading`, `success`, `empty`, `error`, `FIFO`). |
| V. Vietnamese Statutory Fidelity & Non-Destructive Auditability | PASS | Uses Law 88/2015/QH13 & Circular 99/2025/TT-BTC labels (`131`, `331`, `Cấn trừ công nợ`). |

## Project Structure

### Documentation (this feature)

```text
specs/031-ar-misa-fast-ux/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
└── contracts/
    └── ar-ui-contract.md
```

### Source Code (repository root)

```text
frontend/src/
├── pages/
│   ├── WorkspacePage.tsx                     # Wire AR -> CashBankFormPage pre-fill draft + key={company_id}
│   ├── reporting/
│   │   ├── ArApSummaryPage.tsx               # Upgrade to 4 KPIs, search, 4 tabs, [Thu tiền] action
│   │   ├── CustomerArDrawer.tsx              # New slide-over drawer (aging + open invoices)
│   │   └── ArApSummaryPage.test.tsx          # Behavioral DOM tests (loading/success/empty/error/drawer)
│   └── cash/
│       ├── CashBankFormPage.tsx              # Pre-fill props + [Tự động cấn trừ FIFO] + Cấn trừ labels
│       └── CashBankFormPage.test.tsx         # Behavioral DOM tests (pre-fill + FIFO + error/period-lock)
```

**Structure Decision**: Pure frontend slice extending existing `reporting/ArApSummaryPage.tsx` and `cash/CashBankFormPage.tsx`, with one cohesive extracted `CustomerArDrawer.tsx` so `ArApSummaryPage.tsx` stays concise.

## Complexity Tracking

No constitution violations or extra dependencies introduced.
