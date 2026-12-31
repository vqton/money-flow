# Implementation Plan: Cash & Bank Hub Upgrade (`038-cash-bank-hub-upgrade`)

**Spec**: [spec.md](file:///d:/money-flow/specs/038-cash-bank-hub-upgrade/spec.md)

## Summary
1. **Backend** (`src/treasury/cash_hub.rs`, new; registered in `src/lib.rs`):
   - `POST /api/v1/treasury/cash/transfers` — internal transfer (`Dr dest / Cr source`), idempotent, period-lock, `audit_logs`.
   - `GET /api/v1/treasury/cash/book?account=1111&period_code=YYYY-MM` — Sổ quỹ/NH rows with opening, running balance, closing (exact `Decimal`).
   - Reuse existing `POST /api/v1/treasury/cash/transactions` (direct mode) and `GET .../cash/transactions` (list) unchanged.
   - Pure fns `build_transfer_lines`, `compute_running_balance` with unit tests.
2. **Frontend** (`frontend/src/pages/cash/`):
   - `CashBankListPage.tsx`: 4 KPI cards + date/account filter (client-side from list data).
   - `CashBankFormPage.tsx`: add mode `DIRECT` (maps to existing direct API) + `TRANSFER`.
   - `CashBookTab.tsx` (S07/S08) with print.
   - `api/client.ts`: `treasuryApi.postTransfer`, `getCashBook`, `postDirectCash`.
3. **Tests**: `tests/cash_hub_integration.rs` (`#[ignore]` PG), Vitest DOM tests.

## Technical Context
- Rust 2024, actix-web 4, sqlx, `rust_decimal`; React 19 + AntD 5 + Vitest.
- DB: no migrations (reuse `vouchers`, `voucher_lines`, `audit_logs`).
- Reuse `post_voucher_in_tx` (idempotency first, period lock second).
- Files <500 lines; `key={activeClient?.company_id}` on hub page; `destroyOnHidden`.

## Constitution Check
Zero-float PASS · Tenant isolation (`ActiveClient::resolve`) PASS · Backend-first PASS · Audit atomic PASS · No float/`unwrap` PASS.
