# Research: Multi-Line Sales Invoice & E-Invoice UX (Nâng cấp Bán hàng)

**Feature**: `029-sale-invoice-misa-fast-ux` | **Date**: 2026-12-30

## Decision 1: Dedicated Multi-Line Endpoint `POST /api/v1/trading/sale-invoices`
- **Decision**: Add `POST /api/v1/trading/sale-invoices` in `src/trading/sale_invoice.rs` (exported in `src/trading/mod.rs`, registered in `src/lib.rs`), keeping `POST /api/v1/trading/sales` intact for backward compatibility.
- **Rationale**: Mirrors `purchase_invoice.rs` (`POST /api/v1/trading/purchase-invoices`). Handles 1..N item lines, per-line VAT (`0/5/8/10/KCT`), `CREDIT` (`131*` + `ar_ap_ledger` `CUSTOMER` `INCREASE`) vs `CASH` (`111*`) / `BANK` (`112*`), and `EInvoiceMeta` (`01/GTGT`).

## Decision 2: Idempotency Before Period-Lock & Stock-Lock, Deterministic Lock Order
- **Decision**:
  1. Check `vouchers` by `(company_id, idempotency_key)` first inside `tx`. If found, verify semantic payload (`posting_date`, `description`, `lines`) and return `200 OK` (`replayed: true`) or `409 Conflict` **before** calling `ensure_open_period` or locking `inventory_balances`.
  2. Call `ensure_open_period` (`accounting_periods FOR UPDATE`) **before** locking `inventory_balances FOR UPDATE`.
  3. Aggregate/sort unique `item_id`s in ascending order and lock `inventory_balances ... FOR UPDATE` in ascending `item_id` order to prevent concurrent multi-line deadlocks.
  4. Re-check `23505` if concurrent duplicate inserts occur.

## Decision 3: Frontend 3-Tab `SalesFormPage.tsx` Upgrade
- **Decision**: Upgrade `frontend/src/pages/trading/SalesFormPage.tsx` to the 3-tab MISA AMIS / FAST Business UX (`1. Hàng tiền & Xuất kho`, `2. Hóa đơn GTGT & XML HĐĐT`, `3. Diễn giải & Tham chiếu`), preserving exported `computeSalePreviewScaled` for existing unit test compatibility while adding `computeSaleLinesPreviewScaled`.
