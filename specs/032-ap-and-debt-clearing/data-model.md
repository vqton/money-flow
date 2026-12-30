# Data Model: AP Hub (331) & Standalone Debt Clearing (`Cấn trừ công nợ`)

**Feature**: `032-ap-and-debt-clearing` | **Date**: 2026-12-30

## Backend Entities

### 1. `ar_ap_clearing_runs` (`migrations/client/0024_ar_ap_clearing_runs.sql`)
- `id`: `BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY`
- `company_id`: `VARCHAR(20) NOT NULL`
- `idempotency_key`: `VARCHAR(64) NOT NULL` — `UNIQUE (company_id, idempotency_key)`
- `partner_type`: `VARCHAR(16) NOT NULL CHECK (partner_type IN ('CUSTOMER', 'SUPPLIER'))`
- `partner_id`: `BIGINT NOT NULL`
- `clearing_date`: `DATE NOT NULL`
- `currency_code`: `VARCHAR(8) NOT NULL`
- `total_cleared_vnd`: `NUMERIC(18,4) NOT NULL CHECK (total_cleared_vnd > 0)`
- `fx_gain_515`: `NUMERIC(18,4) NOT NULL DEFAULT 0`
- `fx_loss_635`: `NUMERIC(18,4) NOT NULL DEFAULT 0`
- `fx_voucher_id`: `BIGINT NULL REFERENCES vouchers(id)`
- `payload_hash`: `VARCHAR(64) NOT NULL`
- `created_by`: `BIGINT NOT NULL`
- `created_at`: `TIMESTAMPTZ NOT NULL DEFAULT NOW()`

### 2. `UnappliedCreditDto` (Read Model)
- `voucher_id`: `i64` (`ar_ap_ledger.voucher_id` where `direction = 'DECREASE'`)
- `voucher_number`: `String`
- `voucher_type`: `String` (`CASH_RECEIPT`, `BANK_RECEIPT`, `CASH_PAYMENT`, `BANK_PAYMENT`, `PURCHASE_RETURN`, `SALES_RETURN`, `OPENING_BALANCES`, etc.)
- `partner_id`: `i64`
- `posting_date`: `NaiveDate`
- `original_amount`: `Decimal` (VND)
- `allocated_amount`: `Decimal` (VND)
- `unapplied_amount`: `Decimal` (VND, `> 0`)
- `currency_code`: `String`
- `exchange_rate`: `Decimal`
- `unapplied_foreign_amount`: `Option<Decimal>`

### 3. `ClearDebtRequest` / `ClearDebtItem`
- `partner_type`: `'CUSTOMER' | 'SUPPLIER'`
- `partner_id`: `i64`
- `clearing_date`: `NaiveDate`
- `currency_code`: `String` (defaults to `'VND'`)
- `idempotency_key`: `String` (`1..=64` non-empty)
- `items`: `Vec<ClearDebtItem>` (`>= 1` items, each `{ settlement_voucher_id: i64, invoice_voucher_id: i64, amount: Decimal, foreign_amount?: Decimal }`, `amount > 0`, unique `(settlement_voucher_id, invoice_voucher_id)` pairs)

## Frontend View Models

### 4. `SettlementDraft` (Replaces `ArReceiptDraft`)
- `mode`: `'AR_RECEIPT' | 'AP_PAYMENT'`
- `partnerId`: `number`
- `invoiceId?`: `number`
- `currencyCode?`: `'VND' | 'USD' | 'EUR' | 'JPY'`
- `amount?`: `string`
