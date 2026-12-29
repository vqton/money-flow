# Implementation Plan: Full Statutory Statement of Financial Position (MISA AMIS Standard)

**Branch**: `015-financial-position-report` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

Upgrade `FinancialStatementsPage.tsx` (`B 01-DN` / `B01a-DNN` tab) from a 3-row summary into a MISA AMIS-style 5-column statutory Statement of Financial Position (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Số cuối năm`, `Số đầu năm`) backed directly by `BalanceSheetDto.lines`, adding a `Tham số` modal, zero-row filtering, negative-parentheses formatting, `Nạp lại` refresh, `Thuyết minh` tab jump, line drill-down `Drawer`, Print, and unified Export dropdown.

## Technical Context

**Language/Version**: TypeScript 5.x + React 19  
**Primary Dependencies**: Ant Design 5 (`vi_VN`), TanStack Query, Vitest (`react-dom/server`)  
**Storage**: N/A (consumes existing `GET /api/v1/reports/balance-sheet`)  
**Testing**: Vitest (`npm test`), `tsc -b && vite build` (`npm run build`), live `/browser` verification  
**Target Platform**: Web browser (`1280x800`+)  
**Project Type**: Frontend enhancement on existing backend DTOs  
**Constraints**: Zero-float decimal string formatting & zero-detection; backward-compatible `FinancialStatementsPage` props; no silent fallback sample arrays  
**Scale/Scope**: `frontend/src/api/client.ts`, `frontend/src/pages/reporting/format.ts`, `frontend/src/pages/reporting/FinancialStatementsPage.tsx`, `FinancialStatementsPage.test.tsx`, `WorkspacePage.tsx`

## Constitution Check

- **I. Financial Safety & Zero-Float Guarantee:** PASS — Uses string-based `formatReportAmount` and `isZeroDecimal` without `Number`/`parseFloat`.
- **II. Two-Plane Tenant Isolation:** PASS — Keyed by `FinancialStatementsPage` query keys (`['reporting', 'balance-sheet', effectiveAsOf]`) cleared on client switch.
- **IV. Backend-First, Contract-Driven & Test-First Delivery:** PASS — `BalanceSheetDto.lines` already exists in `src/reporting/b01_dn.rs`; TDD `renderToStaticMarkup` tests written first.
- **V. Vietnamese Statutory Fidelity:** PASS — Preserves `B 01-DN` (`TT99_2025`) and `B01a-DNN` (`TT133_2016`) statutory line codes and equilibrium check (`270 == 440`).

## Project Structure

```text
frontend/src/
├── api/
│   └── client.ts                                      # Ensure BalanceSheetDto includes fiscal_year_start & lines
├── pages/
│   ├── WorkspacePage.tsx                              # Pass onOpenGeneralLedger={() => navigate('ACC-GL-004')}
│   └── reporting/
│       ├── format.ts                                  # formatReportAmount (parentheses), isZeroDecimal
│       ├── FinancialStatementsPage.tsx                # 5-column B01-DN/B01a-DNN, Tham số modal, Nạp lại, Drill-down Drawer, Print/Export
│       └── FinancialStatementsPage.test.tsx           # TDD tests for 5-column lines, opening/closing, negative parens, zero filter, TT133/TT99
```

## Complexity Tracking

No Constitution violations.
