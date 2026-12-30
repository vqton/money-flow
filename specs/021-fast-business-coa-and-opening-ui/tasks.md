---
description: "Task list for feature 021-fast-business-coa-and-opening-ui"
---

# Tasks: FAST Business Online COA & Opening Cutover UI

## Phase 1: API Client & Zero-Float Helpers

- [x] T001 Update `frontend/src/api/client.ts` with `019`/`020` COA & Opening Balance DTOs and methods (`upsertAccount`, `patchAccount`, `deleteAccount`, `seedAccounts`, `getOpeningBalances`, `saveOpeningBalances`)
- [x] T002 Create `frontend/src/utils/decimalMoney.ts` for zero-float scaled `BigInt` (`NUMERIC(18,4)`) arithmetic, FX VND rounding, and `isControlOpeningAccount`

## Phase 2: FAST Business Pages (TDD)

- [x] T003 [P] Write Vitest DOM behavioral tests in `frontend/src/pages/setup/ChartOfAccountsPage.test.tsx` (loading, tree hierarchy + flags, empty, error)
- [x] T004 [P] Upgrade `frontend/src/pages/setup/ChartOfAccountsPage.tsx` to FAST Business Tree-Grid + filter pills + CRUD Modal + server-derived role guards
- [x] T005 [P] Update `frontend/src/pages/setup/OpeningBalancesPage.test.tsx` with Vitest DOM behavioral tests (loading, 3-tab cutover snapshot, error, zero-float `BigInt` equilibrium)
- [x] T006 [P] Upgrade `frontend/src/pages/setup/OpeningBalancesPage.tsx` to FAST Business 3-tab Subledger Cutover (`TK Tổng hợp`, `Công nợ 131/331`, `Tồn kho 15x`)

## Phase 3: Verification & Review

- [x] T007 Run `npm test && npm run build` in `frontend/`
- [x] T008 Run `/requesting-code-review` and live browser verification (`browser` subagent) across COA & Opening Balances flows
