# Wave 10 Plan: Accounting Business Modules (Priority Order 1–8)

**Goal:** Wire all 8 accounting business modules end-to-end between Actix Web (`src/`) and React (`frontend/src/pages/`) in business-priority order, replacing remaining local `useState` stubs with live `useQuery`/`useMutation` calls.

## Business-Priority Slices

1. **Company Setup & Accounting Configuration (`ACC-SET-001`, `ACC-SET-002`)**
   - Wire `AccountingPeriodsPage.tsx` to `setupApi.listPeriods` & `setupApi.togglePeriod`.
2. **Master Data & Opening Balances (`ACC-MDM-001..003`, `ACC-SET-003..004`)**
   - Wire `ChartOfAccountsPage.tsx`, `OpeningBalancesPage.tsx`, `PartnersPage.tsx`, `ItemsPage.tsx` to `setupApi` & `mdmApi`.
3. **Purchasing & Sales (`ACC-PUR-001..002`, `ACC-SAL-001..002`)**
   - Wire `PurchaseListPage`, `PurchaseFormPage`, `SalesListPage`, `SalesFormPage` to `tradingApi`.
4. **Inventory & Weighted-Average Cost (`ACC-INV-001..002`, `ACC-INV-004`)**
   - Wire `InventoryListPage`, `InventoryFormPage`, `InventoryValuationPage` to `inventoryApi`.
5. **Cash, Bank, AR & AP (`ACC-CASH-001..002`, `ACC-ARAP-001`)**
   - Wire `CashBankListPage`, `CashBankFormPage`, `ArApSummaryPage` to `cashApi` & `reportingApi`.
6. **General Ledger & Reconciliation (`ACC-GL-001`, `ACC-GL-004..005`)**
   - Wire `VoucherListPage`, `GeneralLedgerPage`, `TrialBalancePage` to `glApi`.
7. **Tax & Financial Statements (`ACC-TAX-001`, `ACC-REP-001`)**
   - Wire `VatDeclarationPage`, `FinancialStatementsPage` to `reportingApi`.
8. **Period Closing (`ACC-GL-006`)**
   - Wire `PeriodClosePage` to `setupApi.togglePeriod(..., true)`.

## Verification
- `npm test` + `npm run build` in `frontend/`.
- `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- `/requesting-code-review` before `git sync`.
