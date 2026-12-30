# Implementation Plan: FAST Business Online COA & Opening Cutover UI (`021-fast-business-coa-and-opening-ui`)

**Branch**: `021-fast-business-coa-and-opening-ui` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/021-fast-business-coa-and-opening-ui/spec.md)

## Summary

Upgrade `ChartOfAccountsPage.tsx` to a FAST Business Online expandable Tree-Grid + CRUD Modal wired to `020` backend APIs, and upgrade `OpeningBalancesPage.tsx` to a FAST Business 3-tab Subledger Cutover workspace (`TK Tổng hợp`, `Công nợ 131/331`, `Tồn kho 15x`) wired to `019` backend APIs, with zero-float `BigInt` (`NUMERIC(18,4)`) totals, date-aware period lock, server-derived role guards, Vitest DOM behavioral tests, and live browser verification.

## File Map

- `frontend/src/api/client.ts`: Typed `AccountDto` (with `parent_code`, `account_level`, `is_detail`, `is_debt_account`, `is_fx_tracked`, `is_system`, `name_en`), `upsertAccount`, `patchAccount`, `deleteAccount`, `seedAccounts`, `getOpeningBalances`, `saveOpeningBalances(OpeningBalancesRequest)`.
- `frontend/src/utils/decimalMoney.ts`: Zero-float `BigInt` (`NUMERIC(18,4)`) parsing, formatting, FX-to-VND conversion, and `isControlOpeningAccount` helper.
- `frontend/src/pages/setup/ChartOfAccountsPage.tsx`: FAST Business Tree-Grid + search/filter pills + `Nạp DM chuẩn` + Create/Edit modal + `PATCH`/`DELETE` actions.
- `frontend/src/pages/setup/OpeningBalancesPage.tsx`: FAST Business 3-tab Cutover + summary KPI bar + date-aware period lock + `GET`/`POST` snapshot & idempotency.
- `frontend/src/pages/setup/ChartOfAccountsPage.test.tsx` & `OpeningBalancesPage.test.tsx`: Vitest DOM behavioral tests (`renderToStaticMarkup` + `vi.mock('@tanstack/react-query')`).
