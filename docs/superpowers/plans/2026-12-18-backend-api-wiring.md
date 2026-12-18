# Backend API Wiring Plan (Wave 1–3 Frontend ↔ Actix Web)

**Goal:** Replace all frontend-only `$state` stubs in Wave 1–3 pages with live `useQuery` / `useMutation` calls to the Actix Web backend (`/api/v1/...`).

## Tasks

1. **Extend `frontend/src/api/client.ts`**
   - Add typed API clients for:
     - `firmApi` (register, provision, activate, health)
     - `setupApi` (`company`, `periods`, `accounts`, `opening-balances`)
     - `mdmApi` (`partners`, `items`, `warehouses`)
     - `glApi` (`vouchers`, `post`, `reverse`, `trial-balance`, `general-ledger`, `close`)
     - `cashApi` (`transactions`, `create`)
     - `tradingApi` (`purchases`, `sales`)
     - `inventoryApi` (`movements`, `valuation`, `reconcile`)
     - `reportingApi` (`ar-ap`, `vat`, `financial-statements`)

2. **Wire Wave 1 (`WorkspacePage`, `ClientOnboardingPage`, `AccountingPeriodsPage`, `ChartOfAccountsPage`, `OpeningBalancesPage`)**
   - Fetch periods & KPIs via `useQuery`; mutate via `useMutation` + `queryClient.invalidateQueries`.

3. **Wire Wave 2 (`PartnersPage`, `ItemsPage`, `WarehousesPage`, `VoucherList/Form/DetailPage`, `GeneralLedgerPage`, `TrialBalancePage`, `PeriodClosePage`)**
   - Replace hardcoded arrays with `useQuery` and wire Create/Post/Reverse/Close mutations.

4. **Wire Wave 3 (`CashBank*`, `Purchase*`, `Sales*`, `Inventory*`, `ArApSummaryPage`, `VatDeclarationPage`, `FinancialStatementsPage`)**
   - Replace hardcoded arrays with `useQuery` and wire Create/Valuation mutations.

5. **Verification**
   - Vitest unit tests for new API client functions + `npm test` + `npm run build`.
   - Run `/requesting-code-review` before `git sync`.
