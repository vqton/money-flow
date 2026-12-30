# Research: Inventory Module UX & Multi-Line Warehouse Operations

**Feature**: `030-inventory-misa-fast-ux` | **Date**: 2026-12-30

## Decision 1: `GET /api/v1/trading/inventory-balances` & `POST /api/v1/trading/inventory-vouchers`
- **Decision**: Add `src/trading/inventory_ops.rs` providing `GET /api/v1/trading/inventory-balances` (live stock-on-hand by warehouse + item) and `POST /api/v1/trading/inventory-vouchers` (multi-line `RECEIPT`, `ISSUE`, `TRANSFER`), keeping existing `/goods-receipts`, `/goods-issues`, and `/transfers` intact.
- **Rationale**: Existing endpoints are single-item only and there was no endpoint listing `inventory_balances` directly for the UI. Multi-line `inventory-vouchers` checks idempotency before `ensure_open_period` and `inventory_balances FOR UPDATE`, locks items in ascending `item_id` order (and `low_wh, high_wh` for `TRANSFER`), and enforces `gl_impact = false` for `TRANSFER`.
