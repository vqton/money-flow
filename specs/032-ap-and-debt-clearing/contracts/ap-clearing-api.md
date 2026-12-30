# API & UI Contracts: AP Hub (331) & Standalone Debt Clearing

**Feature**: `032-ap-and-debt-clearing` | **Date**: 2026-12-30

## 1. `GET /api/v1/treasury/ar-ap/unapplied-credits`

- **Auth**: Authenticated user + `ActiveClient::resolve` (`401` if unauthenticated)
- **Query**:
  - `partner_type`: `'CUSTOMER' | 'SUPPLIER'` (`422` if invalid)
  - `partner_id`: `Option<i64>`
- **Response (`200 OK`)**: `UnappliedCreditDto[]` ordered by `posting_date ASC, voucher_id ASC`.

## 2. `POST /api/v1/treasury/ar-ap/clear`

- **Auth**: Authenticated user + `ActiveClient::resolve` (`401` if unauthenticated)
- **Request Body**: `ClearDebtRequest`
- **Validation & Business Rules**:
  - `items` must be non-empty, no duplicate `(settlement_voucher_id, invoice_voucher_id)` pairs, all `amount > 0` (`422` on violation).
  - All `settlement_voucher_id` must belong to `POSTED`, non-`FULL_REVERSAL` `DECREASE` rows for `(company_id, partner_type, partner_id, currency_code)` with sufficient `unapplied_amount`.
  - All `invoice_voucher_id` must belong to `POSTED`, non-`FULL_REVERSAL` `INCREASE` rows for `(company_id, partner_type, partner_id, currency_code)` with sufficient `open_amount`.
  - Reject if `(invoice_voucher_id, settlement_voucher_id)` already exists in `ar_ap_allocations` (`422`).
  - If `currency_code != 'VND'` and `fx_gain_515 > 0 || fx_loss_635 > 0`, enforce `ensure_open_period(clearing_date)` (`422 PERIOD_CLOSED`) and post a balanced FX voucher (`515`/`635` vs `131`/`331`).
  - Record `audit_logs` (`entity_type = "AR_AP_CLEARING"`, `action = "CLEAR_AR_AP"`).
- **Idempotency**:
  - First run: `201 Created` with `{ clearing_run_id, partner_type, partner_id, total_cleared_vnd, fx_gain_515, fx_loss_635, fx_voucher_id, cleared_count }`.
  - Repeat with same `idempotency_key` & identical `payload_hash`: `200 OK`.
  - Repeat with same `idempotency_key` & different `payload_hash`: `409 Conflict`.

## 3. Frontend Component Contracts

- **`PartnerArApDrawer`** (`frontend/src/pages/reporting/PartnerArApDrawer.tsx`):
  - Props: `open`, `partnerType: 'CUSTOMER' | 'SUPPLIER'`, `partner: PartnerArApRow | null`, `agingRow`, `asOf`, `onClose`, `onSettlePayment`.
- **`DebtClearingTab`** (`frontend/src/pages/reporting/DebtClearingTab.tsx`):
  - Selects `partnerType` (`131` / `331`), `partnerId`, `currencyCode`, `clearingDate`, displays unapplied credits (`DECREASE`) + open invoices (`INCREASE`), supports manual pair amounts or `[Tự động cấn trừ FIFO]`, and submits `POST /api/v1/treasury/ar-ap/clear`.
