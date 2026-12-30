# Research: AP Hub (331) & Standalone Debt Clearing (`Cấn trừ công nợ`)

**Feature**: `032-ap-and-debt-clearing` | **Date**: 2026-12-30

## 1. Append-Only `ar_ap_allocations` & Unique Pair Constraint

- **Finding**: `migrations/client/0014_ar_ap_allocations.sql` enforces `UNIQUE (company_id, invoice_voucher_id, settlement_voucher_id)` and an immutability trigger (`fn_deny_ar_ap_allocation_mutation`) blocking `UPDATE`/`DELETE`.
- **Decision**: Standalone `POST /api/v1/treasury/ar-ap/clear` validates inside the transaction that `(invoice_voucher_id, settlement_voucher_id)` does not already exist in `ar_ap_allocations` (returning `422 ALREADY_CLEARED_PAIR` if already paired) and checks remaining open invoice balance + remaining unapplied credit balance under row locks (`FOR UPDATE` on `ar_ap_ledger` / `vouchers`) before inserting.
- **Rationale**: Prevents opaque `23505` errors on duplicate pairs while respecting the append-only audit invariant.

## 2. Idempotency for Standalone `Cấn trừ công nợ`

- **Decision**: Add `migrations/client/0024_ar_ap_clearing_runs.sql` with `UNIQUE (company_id, idempotency_key)` and `payload_hash` (SHA-256 of canonical `partner_type`, `partner_id`, `clearing_date`, and sorted `(settlement_voucher_id, invoice_voucher_id, amount)` items).
- **Rationale**: Per `GEMINI.md` Idempotency Gate, catch `23505` on `INSERT INTO ar_ap_clearing_runs`, rollback `tx`, re-query on the pool, and return `200 OK` when `payload_hash` matches or `409 Conflict` when it differs.

## 3. Foreign-Currency Realized FX (`515`/`635`) During Post-Hoc Clearing

- **Decision**: For each clearing pair, compare `settlement_voucher_id`'s booked rate (`amount / foreign_amount` or `exchange_rate`) vs `invoice_voucher_id`'s booked rate (`l.exchange_rate`).
  - If `currency_code == 'VND'`, **zero GL entries** are posted (subledger-only `ar_ap_allocations` insert + `audit_logs`).
  - If `currency_code != 'VND'` and `realized_fx_diff != 0`, require `ensure_open_period(clearing_date)` and post a balanced `FX_CLEARING` journal voucher (`515` gain / `635` loss against `131`/`331`), linking `fx_voucher_id` on `ar_ap_clearing_runs`.
- **Rationale**: Maintains strict GL-to-subledger reconciliation (`ar_reconciled` / `ap_reconciled`) for both VND and foreign-currency partners.

## 4. Symmetrical AP (`331`) UI Reuse

- **Decision**: Generalize `CustomerArDrawer.tsx` → `PartnerArApDrawer.tsx` (`partnerType: 'CUSTOMER' | 'SUPPLIER'`) and `ArReceiptDraft` → `SettlementDraft` (`mode: 'AR_RECEIPT' | 'AP_PAYMENT'`).
- **Rationale**: Eliminates duplicated drawer/helper logic between `131` and `331`.
