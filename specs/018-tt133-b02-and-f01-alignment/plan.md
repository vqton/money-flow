# Implementation Plan: Circular 133/2016 `B02-DNN` Line 24 & `F01-DNN` Alignment

**Branch**: `018-tt133-b02-and-f01-alignment` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

1. Update `buildIncomeStatementRows` in `FinancialStatementsPage.tsx` so `TT133_2016` emits Line `24` (`Chi phí quản lý kinh doanh`, `642`) instead of `25`/`26`, using `addDecimalStrings` (`BigInt`).
2. Upgrade `TrialBalancePage.tsx` to display `F01-DNN` (`TT133/2016`) vs `TT99/2025` badge, `Tổng cộng` Debit/Credit footer computed via `addDecimalStrings`, `isZeroDecimal` zero-check (removing `Number(raw) === 0`), `Ẩn TK = 0` toggle, and `Nạp lại` refresh; pass `regimeCode` from `WorkspacePage.tsx`.

## Technical Context

**Language/Version**: TypeScript 5.x + React 19  
**Testing**: Vitest (`npm test`), `tsc -b && vite build` (`npm run build`), live `/browser` verification  
**Constitution Check**: Zero-float (`addDecimalStrings`, `isZeroDecimal`), TDD first, `TT133_2016` statutory fidelity — PASS.
