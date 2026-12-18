# D14 — Frontend Completion Report & Backend Integration Gap List

**Date:** 2026-12-18  
**Scope:** Read-only audit of `frontend/src/` against `D04-complete-screen-inventory.md` (48 screens: 39 implemented + 9 deferred).

---

## 1. Screen & Route Coverage Summary

- **Implemented in `frontend/src/`:** 39 screens (`AUTH-001..002`, `FIRM-DASH-001`, `FIRM-CLI-001..002`, `FIRM-ONB-001`, `FIRM-OPS-001`, `FIRM-AUD-001`, `FIRM-SET-001`, `ACC-DASH-001`, `ACC-SET-001..004`, `ACC-MDM-001..003`, `ACC-GL-001..006`, `ACC-CASH-001..002`, `ACC-PUR-001..002`, `ACC-SAL-001..002`, `ACC-INV-001..002`, `ACC-INV-004`, `ACC-ARAP-001`, `ACC-TAX-001`, `ACC-REP-001`, `ACC-DOC-001`, `ACC-AUD-001`, `ACC-CON-001`, `ACC-SVC-001`).
- **Deferred / Merged (9 screens):** `ACC-SET-005`, `ACC-MDM-004`, `ACC-CASH-003..004`, `ACC-PUR-003`, `ACC-SAL-003`, `ACC-ARAP-002`, `ACC-INV-003`, `ACC-INV-005` (secondary P1 reports/returns).

---

## 2. Backend Integration Gap List (Mock / Local-Only Audit)

| Area | Pages | Current State | Required Backend Integration |
|---|---|---|---|
| **Auth & Firm** | `LoginPage`, `WorkspacePage` (`listClients`, `switchClient`), `ClientOnboardingPage` (`registerClient`) | **Wired** to `/api/v1/auth/*` and `/api/v1/firm/clients*` | Add `/api/v1/auth/change-password` for `ProfilePage`; add DB provision/health & audit endpoints for `DbHealthPage`, `FirmAuditPage`, `FirmSettingsPage`. |
| **Client Setup** | `CompanySetupPage`, `AccountingPeriodsPage`, `ChartOfAccountsPage`, `OpeningBalancesPage` | **Local `useState` / static** | Wire `setupApi.listPeriods`, `togglePeriod`, `listAccounts`, `saveOpeningBalances`, and company config PUT/GET. |
| **Master Data** | `PartnersPage`, `ItemsPage`, `WarehousesPage` | **Local `useState` / static** | Wire `mdmApi.listPartners/createPartner`, `listItems/createItem`, and warehouse/UOM endpoints. |
| **Core GL** | `VoucherFormPage` (`createVoucher`), `VoucherDetailPage` (`reverseVoucher`) | **Mutations wired**; `VoucherListPage`, `GeneralLedgerPage`, `TrialBalancePage`, `PeriodClosePage` **static** | Wire `glApi.listVouchers`, `getVoucher(id)`, `trialBalance`, GL ledger query, and period close endpoint. |
| **Cash, Trading, Inventory** | `CashBank*`, `Purchase*`, `Sales*`, `Inventory*` | **Local `useState` / static** | Wire `cashApi`, `tradingApi`, `inventoryApi` endpoints. |
| **Reporting, Ops, Industries** | `ArApSummaryPage`, `VatDeclarationPage`, `FinancialStatementsPage`, `DocumentRepositoryPage`, `ClientAuditPage`, `ConstructionProjectsPage`, `ServiceContractsPage` | **Static / toast-only** | Wire `reportingApi`, document upload/link, client audit trail, and industry endpoints. |

---

## 3. State, Permission & Feature Flag Audit

- **Client Switching & Logout:** `ClientSelector`, `WorkspacePage` (`switchMutation.onSuccess`), and `handleLogout` all call `queryClient.clear()`.
- **Permissions:** `FIRM-SET-001` is gated on `me.is_system_admin === true` (server-derived from `/api/v1/auth/me`).
- **Feature Flags:** `enableConstruction` and `enableServices` default to `false` in `WorkspacePage.tsx` (hidden from Trading sidebar) — need wiring to `CompanySetupPage` / backend client capabilities so they can be toggled per client.
- **Loading / Empty / Error States:** List & Report tables include `emptyText` / AntD `Empty` and `loading` props where wired; toast-only export buttons need real file download handlers.

---

## 4. Test Coverage Audit

- **Existing Vitest (4 files, 7 tests):** `client.test.ts`, `OpeningBalancesPage.test.tsx`, `VoucherFormPage.test.tsx`, `InventoryValuationPage.test.tsx`.
- **Existing Live E2E:** `AUTH-001` → `FIRM-DASH-001` → `FIRM-CLI-001` → `FIRM-ONB-001` → Logout verified via browser subagent.
- **Missing E2E Tests:** Client switching (`queryClient.clear()`), Voucher Create → Post → Reverse, Purchase/Sales → Inventory → Trial Balance, and Period Close lock (`422 PERIOD_CLOSED`).
