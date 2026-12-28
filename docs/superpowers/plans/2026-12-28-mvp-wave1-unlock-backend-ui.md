# MVP Wave 1: Unlock Built Backend Modules in Frontend UI — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Wire frontend API clients, routes, navigation, and Ant Design 5 pages for all already-implemented backend modules: Fixed Assets (`211`/`214`), Prepaid Expenses (`242`), Payroll (`334`/`338`/`3335`), FX Rates & Period Revaluation (`413`), VAT Ledger (`Bảng kê 01/GTGT`), CIT Provision (`8211`/`3334`), and Financial Notes (`Thuyết minh BCTC`).

**Architecture:** Zero backend changes required—all 14 endpoints already exist and pass tests in `src/`. Extend `frontend/src/api/client.ts` (including `X-Client-Context` routing for `/api/v1/assets/` and `/api/v1/payroll/`), add focused React 19 + Ant Design 5 pages under `frontend/src/pages/`, and register routes/menu items in `AppShell.tsx` and `WorkspacePage.tsx`.

**Tech Stack:** React 19, TypeScript, Vite 6, Ant Design 5, TanStack React Query, Vitest (`react-dom/server` + `vi.mock('@tanstack/react-query')`).

**Spec:** MVP Wave 1 gap closure (unlocking `src/assets/mod.rs`, `src/payroll/mod.rs`, `src/accounting_core/fx.rs`, `src/reporting/tax_ledger.rs`, `src/reporting/financial_notes.rs`).

## Global Constraints

- **Zero-Float Money:** Never use JS `number` (`InputNumber` without `stringMode`, `Number`, `parseFloat`, `+`, `===`) for monetary inputs/totals; store decimal strings and validate with scaled `BigInt` (`NUMERIC(18,4)`).
- **AntD Statistic & Idempotency:** Pass `formatter={(v) => String(v)}` on `<Statistic>` monetary displays; rotate `idempotency_key` only in `onSuccess`.
- **No Silent Fallback:** Surface `useQuery` error `Alert`s; never fall back to `SAMPLE_*` arrays.
- **Vitest DOM Testing:** Use `renderToStaticMarkup` + `vi.mock('@tanstack/react-query')` to assert loading, success, empty, and error DOM states.
- **Verification Gate:** Run `npm test && npm run build` inside `frontend/` after edits.

## Review Focus

- Missing `/api/v1/assets/` or `/api/v1/payroll/` in `isClientPlanePath()` in `frontend/src/api/client.ts` causes `409`/`400` client-context failures on every asset/payroll request.
- Closing period or re-running monthly depreciation/amortization/payroll/CIT/FX with the same `idempotency_key` must surface `replayed: true` cleanly without rotating key on error.
- Monetary inputs (`original_cost`, `total_amount`, `rate`, `closing_rate`, `non_deductible_expenses`, `loss_carryforward`) must stay string-mode `Decimal` values.
- `B01-DN` / `VAT` / `Financial Notes` tabs must handle `isError` with visible `Alert` rather than blank screen.
- Client switch must invalidate/clear new query keys (`assets`, `prepaids`, `payroll`, `fx`, `vat-ledger`, `financial-notes`) automatically via `queryClient.clear()`.

---

### Task 1: API Client & `X-Client-Context` Routing

**Files:**
- Modify: `frontend/src/api/client.ts`
- Test: `frontend/src/api/client.test.ts`

**Interfaces:**
- Produces in `frontend/src/api/client.ts`:
  - `assetsApi`: `listFixedAssets()`, `createFixedAsset(payload)`, `depreciatePeriod(payload)`, `listPrepaidExpenses()`, `createPrepaidExpense(payload)`, `amortizePeriod(payload)`
  - `payrollApi`: `listRuns(periodCode?)`, `runPayroll(payload)`
  - `fxApi`: `listRates()`, `upsertRate(payload)`, `revaluePeriod(periodCode, payload)`
  - `taxApi` / `reportingApi` additions: `vatLedger(periodCode, direction?)`, `postCitProvision(payload)`, `financialNotes(periodCode)`

- [ ] **Step 1: Write failing test for `X-Client-Context` on `/api/v1/assets/` and `/api/v1/payroll/`**

In `frontend/src/api/client.test.ts`, add test asserting `apiFetch('/api/v1/assets/fixed-assets')` and `apiFetch('/api/v1/payroll/runs')` attach `X-Client-Context` header when `setExpectedClientContext('0101234567')` is active.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd frontend; npm test -- src/api/client.test.ts`
Expected: FAIL because `isClientPlanePath` does not match `/api/v1/assets/` or `/api/v1/payroll/`.

- [ ] **Step 3: Update `isClientPlanePath` and add typed API methods in `frontend/src/api/client.ts`**

Add `path.startsWith('/api/v1/assets/') || path.startsWith('/api/v1/payroll/')` to `isClientPlanePath`, and export `assetsApi`, `payrollApi`, `fxApi`, `vatLedger`, `postCitProvision`, `financialNotes` matching exact Rust DTO fields (`FixedAssetDto`, `PrepaidExpenseDto`, `PeriodRunResponse`, `PayrollRunDto`, `ExchangeRateDto`, `FxRevaluationDto`, `VatLedgerRowDto`, `CitProvisionDto`).

- [ ] **Step 4: Run test to verify it passes**

Run: `cd frontend; npm test -- src/api/client.test.ts`
Expected: PASS.

- [ ] **Step 5: Commit**

`git add frontend/src/api/client.ts frontend/src/api/client.test.ts`
`git commit -m "feat(frontend): add client-context routing and APIs for assets, payroll, fx, tax, notes"`

---

### Task 2: Fixed Assets (`211`/`214`) & Prepaid Expenses (`242`) Page

**Files:**
- Create: `frontend/src/pages/assets/AssetsPrepaidPage.tsx`
- Test: `frontend/src/pages/assets/AssetsPrepaidPage.test.tsx`

**Interfaces:**
- Consumes: `assetsApi` from `frontend/src/api/client.ts`, `formatVnd`, `getErrorMessage` from `frontend/src/pages/reporting/format.ts`
- Produces: `AssetsPrepaidPage({ activePeriod }: { activePeriod: string })`

- [ ] **Step 1: Write failing behavioral DOM tests**

In `frontend/src/pages/assets/AssetsPrepaidPage.test.tsx`, mock `@tanstack/react-query` and assert:
1. Loading state renders spinner/loading indicator.
2. Error state renders `Alert` with error message (no sample fallback).
3. Empty state renders empty tables for Fixed Assets & Prepaid Expenses.
4. Success state renders asset row (`code`, `name`, `original_cost`, `remaining_nbv`) and triggers `Khấu hao kỳ` / `Phân bổ kỳ` buttons.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd frontend; npm test -- src/pages/assets/AssetsPrepaidPage.test.tsx`
Expected: FAIL (`Cannot find module './AssetsPrepaidPage'`).

- [ ] **Step 3: Implement `AssetsPrepaidPage.tsx`**

Two AntD `<Tabs>` (`Tài sản cố định (211/214)` and `Chi phí trả trước (242)`). Each tab has:
- Register modal/form using string-mode decimal validation (`original_cost` / `total_amount` > 0, `useful_life_months` > 0, `start_date`).
- `Chạy khấu hao kỳ {activePeriod}` / `Chạy phân bổ kỳ {activePeriod}` button generating `crypto.randomUUID()` `idempotency_key` (rotated only in `onSuccess`) and displaying `voucher_id` + `replayed` status banner.

- [ ] **Step 4: Run test to verify it passes**

Run: `cd frontend; npm test -- src/pages/assets/AssetsPrepaidPage.test.tsx`
Expected: PASS.

- [ ] **Step 5: Commit**

`git add frontend/src/pages/assets/AssetsPrepaidPage.tsx frontend/src/pages/assets/AssetsPrepaidPage.test.tsx`
`git commit -m "feat(frontend): add Fixed Assets (211/214) and Prepaid Expenses (242) page"`

---

### Task 3: Payroll (`334`/`338`/`3335`) & Employees/Departments View

**Files:**
- Create: `frontend/src/pages/payroll/PayrollPage.tsx`
- Test: `frontend/src/pages/payroll/PayrollPage.test.tsx`

**Interfaces:**
- Consumes: `payrollApi`, `treasuryApi` (`listEmployees`, `createEmployee`, `listDepartments`, `createDepartment` — add to `client.ts` if not already exported)
- Produces: `PayrollPage({ activePeriod }: { activePeriod: string })`

- [ ] **Step 1: Write failing behavioral DOM tests**

In `frontend/src/pages/payroll/PayrollPage.test.tsx`, assert loading, error `Alert`, empty state, and success state displaying `PayrollRunDto` columns (`period_code`, `total_gross`, `total_employee_ins`, `total_employer_ins`, `total_pit`, `total_net`, `voucher_id`).

- [ ] **Step 2: Run test to verify it fails**

Run: `cd frontend; npm test -- src/pages/payroll/PayrollPage.test.tsx`
Expected: FAIL.

- [ ] **Step 3: Implement `PayrollPage.tsx`**

Two tabs: `Bảng lương theo kỳ (334/338/3335)` (run payroll button for `activePeriod` with `idempotency_key` rotated in `onSuccess` + run history table) and `Nhân viên & Phòng ban` (create/list departments and employees with string-mode `base_salary`, `insurance_salary`, `dependents_count`).

- [ ] **Step 4: Run test to verify it passes**

Run: `cd frontend; npm test -- src/pages/payroll/PayrollPage.test.tsx`
Expected: PASS.

- [ ] **Step 5: Commit**

`git add frontend/src/pages/payroll/PayrollPage.tsx frontend/src/pages/payroll/PayrollPage.test.tsx`
`git commit -m "feat(frontend): add Payroll (334/338/3335) and Employee/Department page"`

---

### Task 4: FX Rates & Period-End Revaluation (`413`) Page

**Files:**
- Create: `frontend/src/pages/gl/FxRevaluationPage.tsx`
- Test: `frontend/src/pages/gl/FxRevaluationPage.test.tsx`

**Interfaces:**
- Consumes: `fxApi`
- Produces: `FxRevaluationPage({ activePeriod }: { activePeriod: string })`

- [ ] **Step 1: Write failing behavioral DOM tests**

In `frontend/src/pages/gl/FxRevaluationPage.test.tsx`, assert loading, error `Alert`, empty rates table, and success state rendering exchange rate rows (`USD`, `rate_date`, `rate`) + revaluation form (`closing_rate`, monetary items list `account_code`, `is_asset`, `foreign_amount`, `book_vnd_amount`).

- [ ] **Step 2: Run test to verify it fails**

Run: `cd frontend; npm test -- src/pages/gl/FxRevaluationPage.test.tsx`
Expected: FAIL.

- [ ] **Step 3: Implement `FxRevaluationPage.tsx`**

Top section: Exchange rate registry (`upsertRate` + table). Bottom section: Period-end VAS 10 FX revaluation (`revaluePeriod(activePeriod, ...)`), string-mode decimal fields, `idempotency_key` rotated in `onSuccess`, displays `net_fx_diff` and posted `voucher_id`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cd frontend; npm test -- src/pages/gl/FxRevaluationPage.test.tsx`
Expected: PASS.

- [ ] **Step 5: Commit**

`git add frontend/src/pages/gl/FxRevaluationPage.tsx frontend/src/pages/gl/FxRevaluationPage.test.tsx`
`git commit -m "feat(frontend): add FX Exchange Rates and VAS 10 Revaluation (413) page"`

---

### Task 5: Enhance Tax (`Bảng kê 01/GTGT` + `CIT 8211/3334`) & Financial Notes (`Thuyết minh BCTC`)

**Files:**
- Modify: `frontend/src/pages/reporting/VatDeclarationPage.tsx`
- Modify: `frontend/src/pages/reporting/FinancialStatementsPage.tsx`
- Test: `frontend/src/pages/reporting/VatDeclarationPage.test.tsx`
- Test: `frontend/src/pages/reporting/FinancialStatementsPage.test.tsx`

**Interfaces:**
- Consumes: `vatLedger`, `postCitProvision`, `financialNotes` from `frontend/src/api/client.ts`

- [ ] **Step 1: Write failing tests for new tabs**

Update `VatDeclarationPage.test.tsx` to assert `Bảng kê 01/GTGT` rows (`invoice_serial`, `invoice_no`, `partner_tax_code`, `vat_amount`) and `Thuế TNDN tạm tính (8211/3334)` tab. Update `FinancialStatementsPage.test.tsx` to assert `Thuyết minh BCTC` tab renders `financial-notes` data and error `Alert` on failure.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd frontend; npm test -- src/pages/reporting/VatDeclarationPage.test.tsx src/pages/reporting/FinancialStatementsPage.test.tsx`
Expected: FAIL.

- [ ] **Step 3: Wire `vat-ledger`, `cit-provision`, and `financial-notes` tabs**

In `VatDeclarationPage.tsx`: add `Bảng kê hóa đơn GTGT (01/GTGT)` tab (filter `INPUT`/`OUTPUT`) and `Thuế TNDN tạm tính (8211/3334)` tab (string-mode `non_deductible_expenses`, `loss_carryforward`, `tax_rate` default `0.20`, `idempotency_key` rotated in `onSuccess`).
In `FinancialStatementsPage.tsx`: add `Thuyết minh BCTC` tab calling `financialNotes(activePeriod)`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd frontend; npm test -- src/pages/reporting/VatDeclarationPage.test.tsx src/pages/reporting/FinancialStatementsPage.test.tsx`
Expected: PASS.

- [ ] **Step 5: Commit**

`git add frontend/src/pages/reporting/VatDeclarationPage.tsx frontend/src/pages/reporting/VatDeclarationPage.test.tsx frontend/src/pages/reporting/FinancialStatementsPage.tsx frontend/src/pages/reporting/FinancialStatementsPage.test.tsx`
`git commit -m "feat(frontend): wire VAT ledger, CIT provision, and Financial Notes tabs"`

---

### Task 6: Register Routes & Sidebar Navigation + Full Build Gate

**Files:**
- Modify: `frontend/src/components/AppShell.tsx`
- Modify: `frontend/src/pages/WorkspacePage.tsx`
- Test: `frontend/src/pages/WorkspacePage.test.tsx`

**Interfaces:**
- Consumes: `AssetsPrepaidPage`, `PayrollPage`, `FxRevaluationPage`
- Produces: New `RouteKey` values `'ACC-AST-001'` (`/assets`), `'ACC-PAY-001'` (`/payroll`), `'ACC-GL-007'` (`/fx-revaluation`)

- [ ] **Step 1: Add route resolution test in `WorkspacePage.test.tsx`**

Assert `resolveRouteFromPath('/assets', true) === 'ACC-AST-001'`, `resolveRouteFromPath('/payroll', true) === 'ACC-PAY-001'`, `resolveRouteFromPath('/fx-revaluation', true) === 'ACC-GL-007'`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd frontend; npm test -- src/pages/WorkspacePage.test.tsx`
Expected: FAIL.

- [ ] **Step 3: Wire routes and menu items in `AppShell.tsx` and `WorkspacePage.tsx`**

Add `'ACC-AST-001' | 'ACC-PAY-001' | 'ACC-GL-007'` to `RouteKey`, add Vietnamese sidebar menu entries (`TSCĐ & CP trả trước`, `Tiền lương & BHXH`, `Tỷ giá & Đánh giá lại`), and render the 3 pages in `WorkspacePage.tsx`.

- [ ] **Step 4: Run full frontend test & production build gate**

Run: `cd frontend; npm test; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; npm run build`
Expected: All Vitest suites PASS and `tsc -b && vite build` exits 0 with zero errors.

- [ ] **Step 5: Commit**

`git add frontend/src/components/AppShell.tsx frontend/src/pages/WorkspacePage.tsx frontend/src/pages/WorkspacePage.test.tsx`
`git commit -m "feat(frontend): register assets, payroll, and FX revaluation routes in workspace"`
