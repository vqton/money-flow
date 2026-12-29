---

description: "Task list for feature 015-financial-position-report"
---

# Tasks: Full Statutory Statement of Financial Position (MISA AMIS Standard)

**Input**: Design documents from `/specs/015-financial-position-report/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/ui-contracts.md`

**Tests**: TDD Vitest tests (`renderToStaticMarkup` + unit helper tests) included before UI implementation.

---

## Phase 1: Foundational Helpers & DTOs

- [x] T001 Extend `BalanceSheetDto` in `frontend/src/api/client.ts` with `fiscal_year_start?: string` and `lines?: BalanceSheetLineDto[]` (`code`, `name_vi`, `opening_amount`, `closing_amount` per `data-model.md#BalanceSheetDto`)
- [x] T002 [P] Add `formatReportAmount(value, negativeInParens)` and `isZeroDecimal(value)` (zero-float string helpers) in `frontend/src/pages/reporting/format.ts` and unit tests in `frontend/src/pages/reporting/format.test.ts`

---

## Phase 2: User Story 1 - Statutory 5-Column Statement of Financial Position (Priority: P1) 🎯 MVP

**Goal**: Render full `BalanceSheetDto.lines` in a 5-column MISA AMIS layout (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Số cuối năm`, `Số đầu năm`) with hierarchy, negative parentheses, company header metadata, and equilibrium banner.

### Tests for US1 (TDD)

- [x] T003 [US1] Add TDD behavioral tests in `frontend/src/pages/reporting/FinancialStatementsPage.test.tsx` verifying 5-column headers (`Số cuối năm`, `Số đầu năm`, `Thuyết minh`), full statutory `lines` rendering, bold totals, negative-in-parentheses formatting `(39.000.000)`, and fallback summary when `lines` is omitted

### Implementation for US1

- [x] T004 [US1] Add `getBsLineMeta(code)` (hierarchy level, `isTotal`, `noteRef`, `accountHint`) and render the 5-column statutory table + company/form header in `frontend/src/pages/reporting/FinancialStatementsPage.tsx`

---

## Phase 3: User Story 2 & 3 - Parameters Modal, Zero Filter, Reload, Note Jump & Drill-Down (Priority: P2/P3)

**Goal**: Add `Tham số` modal (`customAsOf`, `hideZeroRows`, `negativeInParens`), `Nạp lại` refresh, clickable `Thuyết minh` tab switch, and balance drill-down `Drawer` with General Ledger jump.

### Tests for US2 & US3 (TDD)

- [x] T005 [US2] Add Vitest assertions in `frontend/src/pages/reporting/FinancialStatementsPage.test.tsx` for `Tham số`, `Nạp lại`, `In`, and `Xuất khẩu` toolbar controls

### Implementation for US2 & US3

- [x] T006 [US2] Implement `Tham số` modal (`ReportParamsState.customAsOf`, `ReportParamsState.hideZeroRows`, `ReportParamsState.negativeInParens` per `data-model.md#ReportParamsState`), `Nạp lại` refetch, and zero-row filter in `frontend/src/pages/reporting/FinancialStatementsPage.tsx`
- [x] T007 [US3] Implement controlled `activeTab` (`Thuyết minh` badge switches to `'notes'`), line drill-down `Drawer` (`DrillDownLineState` per `data-model.md#DrillDownLineState`), and pass `onOpenGeneralLedger` from `frontend/src/pages/WorkspacePage.tsx`

---

## Phase 4: User Story 4 & Verification (Priority: P4)

**Goal**: Unified `Xuất khẩu` dropdown + `In` button, full Vitest/Vite build gate, and live `/browser` verification.

- [x] T008 [US4] Consolidate `In` (`window.print()`) and `Xuất khẩu` dropdown (`B 01-DN / B01a-DNN (.xlsx)`, `B 02-DN / B02-DNN (.xlsx)`, `B 03-DN (.xlsx)`, `XML HTKK BCTC`) in `frontend/src/pages/reporting/FinancialStatementsPage.tsx`
- [x] T009 Run `npm test` and `npm run build` in `frontend/`, verify live `/browser` rendering on `0109998888` (`TT99/2025`) and `0106661133` (`TT133/2016`), and run `/requesting-code-review`
