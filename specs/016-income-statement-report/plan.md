# Implementation Plan: Full Statutory Income Statement (MISA AMIS Standard)

**Branch**: `016-income-statement-report` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

Upgrade the `B 02-DN` / `B02-DNN` Income Statement tab in `FinancialStatementsPage.tsx` from 5 summary rows to a MISA AMIS-style 5-column statutory table (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Kỳ này`, `Kỳ trước`) rendering all 16 statutory lines (`01`–`60`) from `IncomeStatementDto` and `prior_period`, using exact `BigInt` decimal arithmetic for derived totals (`40`, `50`), shared `Tham số` filtering & `Nạp lại` refetch, clickable `Thuyết minh` jumps, and drill-down `Drawer`.

## Technical Context

**Language/Version**: TypeScript 5.x + React 19  
**Primary Dependencies**: Ant Design 5 (`vi_VN`), TanStack Query, Vitest (`react-dom/server`)  
**Storage**: N/A (consumes existing `GET /api/v1/reports/income-statement`)  
**Testing**: Vitest (`npm test`), `tsc -b && vite build` (`npm run build`), live `/browser` verification  
**Target Platform**: Web browser (`1280x800`+)  
**Project Type**: Frontend enhancement on existing backend DTOs  
**Constraints**: Zero-float `BigInt` arithmetic for derived totals; no silent fallback sample arrays  
**Scale/Scope**: `frontend/src/api/client.ts`, `frontend/src/pages/reporting/format.ts`, `format.test.ts`, `FinancialStatementsPage.tsx`, `FinancialStatementsPage.test.tsx`

## Constitution Check

- **I. Financial Safety & Zero-Float Guarantee:** PASS — `addDecimalStrings` / `subDecimalStrings` use `BigInt` scaled by `10_000n`.
- **II. Two-Plane Tenant Isolation:** PASS — Keyed by `activeCompanyId` + `activePeriod` in `WorkspacePage.tsx`.
- **IV. Backend-First, Contract-Driven & Test-First Delivery:** PASS — `IncomeStatementDto` already exists in `src/reporting/mod.rs`; TDD tests written first.
- **V. Vietnamese Statutory Fidelity:** PASS — `B 02-DN` (`TT99_2025`) and `B02-DNN` (`TT133_2016`) lines `01`–`60`.

## Project Structure

```text
frontend/src/
├── api/
│   └── client.ts                                      # Extend IncomeStatementDto with all 01..60 fields + prior_period
└── pages/reporting/
    ├── format.ts                                      # addDecimalStrings, subDecimalStrings (BigInt)
    ├── format.test.ts                                 # unit tests for exact decimal add/sub
    ├── FinancialStatementsPage.tsx                    # 5-column B02-DN/B02-DNN (16 lines), shared Tham số/Nạp lại/Drawer
    └── FinancialStatementsPage.test.tsx               # TDD tests for B02-DN 5-column rendering & prior_period
```

## Complexity Tracking

No Constitution violations.
