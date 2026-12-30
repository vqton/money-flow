# Research: AR Hub, Customer Aging Drawer & FIFO Receipt Clearing

**Feature**: `031-ar-misa-fast-ux` | **Date**: 2026-12-30

## 1. Backend Readiness & DTO Mapping

- **Decision**: Reuse existing `reportingApi.arApSummary()`, `treasuryApi.arApAging(partnerType, asOf)`, `treasuryApi.listOpenInvoices(partnerType, partnerId?)`, `mdmApi.listCustomers()`, and `treasuryApi.recordArReceipt()` without backend changes.
- **Rationale**: Inspected `src/treasury/allocation.rs` (`L383-L670`):
  - `GET /api/v1/treasury/ar-ap/open-invoices` already accepts `partner_id: Option<i64>` (`None` returns all open customer invoices sorted by `posting_date ASC, voucher_id ASC`), excludes `FULL_REVERSAL` / `REVERSED`, and returns `open_amount`, `currency_code`, `exchange_rate`, `open_foreign_amount`.
  - `GET /api/v1/treasury/ar-ap/aging` returns `bucket_0_30`, `bucket_31_60`, `bucket_61_90`, `bucket_over_90`, `unapplied_credits`, and `net_balance` per `partner_id`, plus `total_net_balance`.
- **Alternatives considered**: Adding a new backend endpoint for standalone post-hoc `Cấn trừ công nợ` (allocating existing unapplied `DECREASE` vouchers to later invoices without a new cash receipt). Rejected for this slice to keep scope focused and ship immediately on verified APIs; documented as a future slice.

## 2. Partner Metadata Enrichment & Aging Labels

- **Decision**: Join `partner_id` from `arApAging` and `listOpenInvoices` on the frontend with `mdmApi.listCustomers()` (already cached by TanStack Query) to display customer `code`, `name`, and `tax_code`.
- **Rationale**: `OpenInvoiceDto` and `PartnerAgingRowDto` carry `partner_id: number` without `partner_name`. Joining in-memory from `customersQuery` avoids redundant backend SQL joins.
- **Note**: Aging buckets in `src/treasury/allocation.rs` are computed from `posting_date` vs `as_of` (`0-30`, `31-60`, `61-90`, `>90` days), not payment-term `due_date`. UI labels reflect this accurately (`Trong hạn 0-30 ngày`, `Quá hạn >30 ngày`).

## 3. Zero-Float Monetary Arithmetic & FIFO Clearing

- **Decision**: Implement a pure helper `computeFifoAllocations(receiptAmount: string, openInvoices: OpenInvoiceDto[], currencyCode: string)` using `parseDecimalScaled` and `formatScaledDecimal` (`BigInt` at `10_000n` scale).
- **Rationale**: Complies with Constitution Principle I (Zero-Float Guarantee) and `GEMINI.md` BigInt rules. For each invoice matching `currencyCode` ordered by `posting_date ASC, voucher_id ASC`:
  - `targetOpen = currencyCode === 'VND' ? inv.open_amount : (inv.open_foreign_amount ?? inv.open_amount)`
  - `alloc = min(remainingScaled, openScaled)`
  - Stops when `remainingScaled <= 0n`.
- **Alternatives considered**: Using JS `number` / `Math.min`. Rejected due to IEEE-754 precision drift on 14-digit VND amounts.

## 4. Navigation Pre-Fill & Client-Switch Isolation

- **Decision**: Pass `arReceiptDraft` state (`{ mode: 'AR_RECEIPT'; partnerId: number; invoiceId?: number; currencyCode?: 'VND' | 'USD' | 'EUR' | 'JPY'; amount?: string } | null`) from `WorkspacePage.tsx` to `CashBankFormPage.tsx`, and reset `arReceiptDraft = null` inside `WorkspacePage.tsx` whenever `activeClient?.company_id` changes or on `onCancel` / `onSaved`.
- **Rationale**: Ensures 1-click `[Thu tiền]` from `ArApSummaryPage` or `CustomerArDrawer` pre-populates `CashBankFormPage` cleanly while guaranteeing zero state leakage across client switches.
