---

description: "Task list for Cash & Bank Hub Upgrade (038)"
---

# Tasks: Cash & Bank Hub Upgrade

**Input**: `/specs/038-cash-bank-hub-upgrade/` (`plan.md`, `spec.md`, `data-model.md`, `contracts/cash-hub-api.md`)

## Phase 1: Backend (US3 transfer, US4 book)

- [X] T001 [P] [US3] [US4] Create `src/treasury/cash_hub.rs`: `TransferRequest.amount`/`CashBookRowDto.balance` per `data-model.md`, pure `build_transfer_lines` + `compute_running_balance` with unit tests, `POST /api/v1/treasury/cash/transfers`, `GET /api/v1/treasury/cash/book`
- [X] T002 [US3] [US4] Export `pub mod cash_hub;` in `src/treasury/mod.rs`, register 2 routes in `src/lib.rs`
- [X] T003 [P] [US2] [US3] [US4] Live PG integration test (`401`, direct payment+VAT, transfer `201`/`200` replay/`422` same account, book opening+receipts−payments=closing) in `tests/cash_hub_integration.rs`

## Phase 2: Frontend API & UI (US1–US4)

- [X] T004 [P] Add `treasuryApi.postTransfer`, `getCashBook`, `postDirectCash` + DTOs in `frontend/src/api/client.ts`
- [X] T005 [US1] KPI cards (`BigInt`-safe via `addDecimalStrings`) + date/account filter in `frontend/src/pages/cash/CashBankListPage.tsx`
- [X] T006 [US2] [US3] Add `CashDirectModal.tsx` and `CashTransferModal.tsx` (VAT, dynamic leaf accounts, e-invoice, idempotency, `destroyOnHidden`) in `frontend/src/pages/cash/`
- [X] T007 [P] [US4] Create `frontend/src/pages/cash/CashBookTab.tsx` (S07/S08 running balance + print) and mount in list page tabs
- [X] T008 [P] Vitest DOM tests (KPIs, error Alert, `CashDirectModalContent`, `CashTransferModalContent`, `CashBookTab`, `CashBookView`) in `frontend/src/pages/cash/CashBankListPage.test.tsx`
- [X] T009 Mount `key={activeClient?.company_id ?? 'none'}` on `CashBankListPage` in `frontend/src/pages/WorkspacePage.tsx`

## Phase 3: Gate

- [X] T010 Run `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo test --test cash_hub_integration -- --ignored`
- [X] T011 Run `npm test && npm run build`, browser verify `/cash`, `codegraph sync`, mark `[X]`, `/requesting-code-review`
