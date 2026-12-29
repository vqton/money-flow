---

description: "Task list for feature 017-cashflow-and-notes-report"
---

# Tasks: MISA AMIS Structured Cash Flow (`B 03-DN`) & Financial Notes (`B 09-DN`)

**Input**: Design documents from `/specs/017-cashflow-and-notes-report/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/ui-contracts.md`

**Tests**: TDD Vitest tests included before component implementation.

---

## Phase 1: TDD Tests (Red)

- [x] T001 Write failing Vitest tests in `frontend/src/pages/reporting/FinancialStatementsPage.test.tsx` for `buildCashFlowRows` (sections `I`/`II`/`III`, bold totals `20`–`70`, `V.01` note ref, `hideZeroRows`), `cf` tab rendering (reconciliation banner + error `Alert`), `notes` tab rendering (`Phần I & II` company/regime, `V.04` `inventory_summary`, `Phần VI` `pnl_breakdown`, error `Alert`), and `TT133_2016` (`B03-DNN` / `B09-DNN`) labels

---

## Phase 2: User Story 1 - Structured Cash Flow (`B 03-DN` / `B03-DNN`) (Priority: P1) 🎯 MVP

- [x] T002 [US1] Create `frontend/src/pages/reporting/CashFlowTab.tsx` exporting `buildCashFlowRows` (`CashFlowDisplayRow` per `data-model.md#CashFlowDisplayRow`) and `<CashFlowTab />` with reconciliation alert, sections `I. HĐKD`/`II. HĐĐT`/`III. HĐTC`, bold totals, `V.01` jump, negative parentheses, `hideZeroRows`, and drill-down trigger

---

## Phase 3: User Story 2 - Structured Financial Notes (`B 09-DN` / `B09-DNN`) (Priority: P2)

- [x] T003 [P] [US2] Create `frontend/src/pages/reporting/FinancialNotesTab.tsx` rendering quick-jump index, expand/collapse-all toggle, `Phần I & II` (`company`), `V.01` (`cash_breakdown`), `V.04` (`inventory_summary`), `V.08` (`fixed_assets`), `V.17` (`taxes`), `V.25` (`equity`), and `Phần VI` (`pnl_breakdown`) with error `Alert`

---

## Phase 4: User Story 3 - Integration & Regime Labels (Priority: P3)

- [x] T004 [US3] Integrate `<CashFlowTab />` and `<FinancialNotesTab />` into `frontend/src/pages/reporting/FinancialStatementsPage.tsx` with regime-aware `B 03-DN`/`B03-DNN` and `B 09-DN`/`B09-DNN` tab labels and Excel export labels
- [x] T005 Run `npm test` and `npm run build` in `frontend/`, verify live `/browser` rendering on `0109998888` (`TT99/2025`) and `0106661133` (`TT133/2016`), and run `/requesting-code-review`
