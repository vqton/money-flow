# API Contract: Multi-Line Sales Invoice (`POST /api/v1/trading/sale-invoices`)

**Feature**: `029-sale-invoice-misa-fast-ux` | **Date**: 2026-12-30

- **Auth**: Authenticated session cookie + `X-Client-Context` (`ActiveClient::resolve`).
- **`201 Created`**: `{ voucher, payment_mode, subtotal, vat_total, grand_total, total_cogs, ar_open_amount, replayed: false }`.
- **`200 OK`**: `{ voucher, payment_mode, subtotal, vat_total, grand_total, total_cogs, ar_open_amount, replayed: true }`.
- **`401`**, **`404`** (missing customer/warehouse/item), **`409`** (idempotency payload mismatch), **`422`** (`INSUFFICIENT_STOCK`, `PERIOD_CLOSED`, `DETAIL_ACCOUNT_REQUIRED`, invalid prefix/qty/price/vat).
