# Data Model: AR Hub, Customer Aging Drawer & FIFO Receipt Clearing

**Feature**: `031-ar-misa-fast-ux` | **Date**: 2026-12-30

## Frontend View Models (Derived from Existing Backend DTOs)

### 1. `ArKpiSummary` (Derived via `BigInt` from `ArApAgingResponseDto`)
- `totalReceivable`: `string` — sum of `bucket_0_30 + bucket_31_60 + bucket_61_90 + bucket_over_90` across all `CUSTOMER` aging rows (or `total_net_balance` when net).
- `current0To30`: `string` — sum of `bucket_0_30`.
- `overdueOver30`: `string` — sum of `bucket_31_60 + bucket_61_90 + bucket_over_90`.
- `unappliedCredits`: `string` — sum of `unapplied_credits` (`Tiền ứng trước chưa cấn trừ`).

### 2. `CustomerArRow` (Joined `PartnerBalanceDto` + `PartnerAgingRowDto` + `CustomerDto`)
- `_rowKey`: `string` (`cust-${partner_id}`) — precomputed row key.
- `partnerId`: `number`
- `code`: `string`
- `name`: `string`
- `taxCode`: `string | null`
- `bucket0To30`: `string`
- `overdueOver30`: `string` (`bucket_31_60 + bucket_61_90 + bucket_over_90`)
- `unappliedCredits`: `string`
- `netBalance`: `string`

### 3. `OpenInvoiceRow` (Enriched `OpenInvoiceDto`)
- `_rowKey`: `string` (`inv-${voucher_id}`) — precomputed row key.
- `voucherId`: `number`
- `voucherNumber`: `string`
- `postingDate`: `string` (`YYYY-MM-DD`)
- `partnerId`: `number`
- `partnerCode`: `string`
- `partnerName`: `string`
- `currencyCode`: `string` (`VND` | `USD` | `EUR` | `JPY`)
- `originalAmount`: `string`
- `allocatedAmount`: `string`
- `openAmount`: `string`
- `openForeignAmount`: `string | null`

### 4. `ArReceiptDraft` (Navigation Pre-fill Payload)
- `mode`: `'AR_RECEIPT'`
- `partnerId`: `number`
- `invoiceId?`: `number`
- `currencyCode?`: `'VND' | 'USD' | 'EUR' | 'JPY'`
- `amount?`: `string` (pre-filled from invoice's open amount when launched from an invoice row)
