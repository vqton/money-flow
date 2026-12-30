# Implementation Plan: Partners KPI & Live AR/AP Balance Grid (`025-partners-kpi-and-balance-ui`)

**Branch**: `025-partners-kpi-and-balance-ui` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/025-partners-kpi-and-balance-ui/spec.md)

## File Map

- `frontend/src/pages/mdm/PartnersPage.tsx`: Add `treasuryApi.arApSummary()` query, 4-card KPI Strip (`<Statistic formatter={(v) => String(v)}>`), filter pills (`ALL: 'Toàn bộ'`, `WITH_BALANCE: 'Còn công nợ > 0'`, `NO_MST: 'Chưa có MST'`), `TK công nợ` (`131`/`331`), `Dư nợ hiện tại` column via `parseScaled4`/`formatScaled4` (`BigInt`), precomputed `_rowKey`, and error `Alert`s.
- `frontend/src/pages/mdm/PartnersPage.test.tsx`: Test populated KPI + balance column, `arApSummary` / `customers` error `Alert`, loading, and empty states via `renderToStaticMarkup`.
- `frontend/src/pages/WorkspacePage.tsx`: Add `key={activeClient?.company_id ?? 'none'}` on `<PartnersPage />`.
