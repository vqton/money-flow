---

description: "Task list for feature 016-income-statement-report"
---

# Tasks: Full Statutory Income Statement (MISA AMIS Standard)

**Input**: Design documents from `/specs/016-income-statement-report/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/ui-contracts.md`

**Tests**: TDD Vitest tests (`renderToStaticMarkup` + unit helper tests) included before UI implementation.

---

## Phase 1: Foundational Helpers & DTOs

- [x] T001 Extend `IncomeStatementDto` in `frontend/src/api/client.ts` with `gross_revenue?`, `revenue_deductions?`, `financial_income?`, `financial_expenses?`, `selling_expenses?`, `admin_expenses?`, `operating_profit?`, `other_income?`, `other_expenses?`, `cit_expense?`, and `prior_period?: IncomeStatementDto | null` (per `data-model.md#IncomeStatementDto`)
- [x] T002 [P] Add `addDecimalStrings(a, b)` and `subDecimalStrings(a, b)` (`BigInt` 4-decimal helpers) in `frontend/src/pages/reporting/format.ts` and unit tests in `frontend/src/pages/reporting/format.test.ts`

---

## Phase 2: User Story 1 - Statutory 5-Column Comparative Income Statement (Priority: P1) 🎯 MVP

**Goal**: Render all 16 statutory `B 02-DN` / `B02-DNN` lines (`01`–`60`) across 5 columns (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Kỳ này`, `Kỳ trước`) with bold profit totals (`10`, `20`, `30`, `40`, `50`, `60`) and negative parentheses.

### Tests for US1 (TDD)

- [x] T003 [US1] Add TDD helper & behavioral tests in `frontend/src/pages/reporting/FinancialStatementsPage.test.tsx` verifying `buildIncomeStatementRows` (all 16 lines `01`–`60`, derived `40`/`50`, `prior_period` comparison, and `hideZeroRows` filtering)

### Implementation for US1

- [x] T004 [US1] Export `buildIncomeStatementRows(data, hideZeroRows)` (`IncomeStatementLineRow` per `data-model.md#IncomeStatementLineRow`) and render the 5-column `B 02-DN` / `B02-DNN` table in `frontend/src/pages/reporting/FinancialStatementsPage.tsx`

---

## Phase 3: User Story 2 & 3 - Shared Parameters, Reload, Note Jump & Drill-Down (Priority: P2/P3)

**Goal**: Share `hideZeroRows`, `negativeInParens`, `Nạp lại` refetch, `Thuyết minh` (`VI.*` -> `'notes'`), and line drill-down `Drawer` with `B 02-DN` / `B02-DNN`.

- [x] T005 [US2] Update `Nạp lại` button to refetch `bsQuery`, `isQuery`, `notesQuery`, and `cfQuery` in `frontend/src/pages/reporting/FinancialStatementsPage.tsx`
- [x] T006 [US3] Generalize `drillLine` `Drawer` to support both `B 01-DN` and `B 02-DN` lines (`account_hint`, `Kỳ này` / `Kỳ trước`, and `Mở Sổ cái & Nhật ký chung`) plus clickable `VI.*` `Thuyết minh` jump in `frontend/src/pages/reporting/FinancialStatementsPage.tsx`

---

## Phase 4: Verification

- [x] T007 Run `npm test` and `npm run build` in `frontend/`, verify live `/browser` rendering on `B 02-DN` (`0109998888`) and `B02-DNN` (`0106661133`), and run `/requesting-code-review`
