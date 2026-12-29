# Implementation Plan: MISA AMIS Structured Cash Flow (`B 03-DN`) & Financial Notes (`B 09-DN`)

**Branch**: `017-cashflow-and-notes-report` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

Extract `CashFlowTab.tsx` (`B 03-DN` / `B03-DNN`) and `FinancialNotesTab.tsx` (`B 09-DN` / `B09-DNN`) from `FinancialStatementsPage.tsx` and upgrade both tabs to MISA AMIS structured layouts:
- `CashFlowTab.tsx`: Sectioned Direct Method table (`I. HĐKD`, `II. HĐĐT`, `III. HĐTC`, `50`–`70`), reconciliation alert, `hideZeroRows`, `negativeInParens`, `V.01` jump, and amount drill-down.
- `FinancialNotesTab.tsx`: Quick-jump index + collapsible statutory sections (`I & II` Company/Regime, `V.01` Cash, `V.04` Inventory SKUs, `V.08` Fixed Assets, `V.17` Taxes, `V.25` Equity, `VI` P&L Breakdown) + expand/collapse-all toggle.

## Technical Context

**Language/Version**: TypeScript 5.x + React 19  
**Primary Dependencies**: Ant Design 5 (`vi_VN`), TanStack Query, Vitest (`react-dom/server`)  
**Storage**: N/A (consumes existing `/api/v1/reports/cash-flow` and `/api/v1/reports/financial-notes`)  
**Testing**: Vitest (`npm test`), `tsc -b && vite build` (`npm run build`), live `/browser` verification  
**Target Platform**: Web browser (`1280x800`+)  
**Project Type**: Frontend modular extraction & enhancement  
**Constraints**: Zero-float decimal string formatting; no silent fallback sample arrays; keep all `.tsx` files cohesive  
**Scale/Scope**: `frontend/src/pages/reporting/{CashFlowTab.tsx,FinancialNotesTab.tsx,FinancialStatementsPage.tsx,FinancialStatementsPage.test.tsx}`

## Constitution Check

- **I. Financial Safety & Zero-Float Guarantee:** PASS — `formatReportAmount` & `isZeroDecimal` string-only.
- **IV. Backend-First, Contract-Driven & Test-First Delivery:** PASS — Backend `CashFlowStatementDto` & `FinancialNotesDto` already exist; TDD tests written first.
- **V. Vietnamese Statutory Fidelity:** PASS — `B 03-DN`/`B 09-DN` (`TT99_2025`) and `B03-DNN`/`B09-DNN` (`TT133_2016`).

## Project Structure

```text
frontend/src/pages/reporting/
├── CashFlowTab.tsx                   # Structured B 03-DN / B03-DNN + buildCashFlowRows
├── FinancialNotesTab.tsx             # Structured B 09-DN / B09-DNN (I..VI, Collapse, quick-jump)
├── FinancialStatementsPage.tsx       # Integrates CashFlowTab & FinancialNotesTab + regime labels
└── FinancialStatementsPage.test.tsx  # TDD tests for B 03-DN, B 09-DN (V.04/VI), TT133 labels, errors
```

## Complexity Tracking

No Constitution violations.
