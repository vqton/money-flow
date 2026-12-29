# Research: Subledger Reversal, Asset Disposal, and Multi-Currency Settlement FX

**Feature**: `011-ledger-completeness-fx`  
**Date**: 2026-12-29

## Decisions & Rationale

### 1. Subledger Reversal Strategy (`void_voucher` in `src/accounting_core/vouchers.rs`)
- **Decision**: Extend `void_voucher` to atomically reverse linked `inventory_movements` and `project_costs` alongside `ar_ap_ledger` inside the single `tx`, rather than creating separate module-specific void endpoints.
- **Rationale**: Accountants void vouchers from a single GL/voucher workflow. `inventory_movements` already has `voucher_id`; adding `voucher_id BIGINT NULL REFERENCES vouchers(id)` to `project_costs` (and populating it in `src/industries/mod.rs`) enables uniform 1-to-1 contra reversal.
- **Inventory Reversal Rules**:
  - Lock `inventory_balances` rows in ascending `(warehouse_id, item_id)` order (`FOR UPDATE`) to avoid deadlocks.
  - Reverse `RECEIPT` / `INCREASE` / `RETURN_IN` / `TRANSFER_IN` by subtracting `qty` and `total_cost` from `inventory_balances`; reject with `422 NEGATIVE_STOCK_ON_REVERSAL` if `qty_on_hand - qty < 0`.
  - Reverse `ISSUE` / `OUT` / `RETURN_OUT` / `TRANSFER_OUT` by adding `qty` and `total_cost` back to `inventory_balances`.
  - Insert contra `inventory_movements` with `movement_type = 'REVERSAL'`, `voucher_id = rev_id`, and signed `qty` / `total_cost`? Wait: keep `qty` and `total_cost` positive or signed? Let's check: in `trading/periodic_costing.rs` and `demo_gate.rs`, how are `inventory_movements` summed? `inventory_balances` is updated directly for real-time balance, and `inventory_movements` records `REVERSAL` with `source_ref = format!("REV-MOV-{}", orig_mov_id)` and signed delta or `REVERSAL` type so movement history is non-destructive!
  - Reject with `422 ACTIVE_ALLOCATION_EXISTS` if `ar_ap_allocations` references `voucher_id` as either `invoice_voucher_id` or `settlement_voucher_id`.
- **Alternatives Considered**: Separate `/trading/void` and `/construction/void` endpoints. Rejected to keep one uniform `POST /api/v1/accounting/vouchers/{id}/void` contract.

### 2. Fixed Asset Disposal (`POST /api/v1/assets/{id}/dispose` in `src/assets/mod.rs`)
- **Decision**: Add `fixed_asset_disposals` table (append-only style with `UNIQUE (company_id, idempotency_key)` and `UNIQUE (company_id, asset_id)`) plus `disposed_at DATE NULL` on `fixed_assets`, and expose `POST /api/v1/assets/{id}/dispose` + `GET /api/v1/assets/disposals`.
- **Rationale**: Preserves `fixed_assets` history while cleanly excluding disposed assets from `depreciate_period` (`WHERE is_active = TRUE`). Follows the exact `23505` idempotency pattern (`FOR UPDATE` period lock -> `INSERT` -> on `23505`, rollback, re-query, return `200 OK` on semantic match or `409 Conflict` on mismatch).
- **Statutory GL Mapping (TT99/TT133)**:
  - `Dr 214 (accum_account) = accumulated_depreciation` (if `> 0`)
  - `Dr 811 = remaining_nbv` (if `> 0`)
  - `Cr 211/213 (asset_account) = original_cost`
  - If `proceeds_amount > 0`: validate `vat_rate` via `validate_vat_rate_for_date`, compute `vat_amount = (proceeds_amount * vat_rate).round_dp(4)`, `Dr <settlement_account> (1111|1121|131) = proceeds_amount + vat_amount`, `Cr 711 = proceeds_amount`, `Cr 3331 = vat_amount` (if `> 0`).
- **Alternatives Considered**: Auto-computing partial-month depreciation inside disposal. Rejected per Assumption A-002 (explicit depreciation run before disposal keeps `asset_depreciation_runs` single-source-of-truth).

### 3. Multi-Currency AR/AP Settlement & Realized FX (`src/treasury/mod.rs`, `src/treasury/allocation.rs`)
- **Decision**: Add `currency_code`, `foreign_amount`, and `exchange_rate` to `ar_ap_ledger`, plus `foreign_amount` and `realized_fx_diff` to `ar_ap_allocations` (migration `0022_ledger_completeness_fx.sql`). Extend `CustomerReceiptRequest`, `SupplierPaymentRequest`, and `CreateVoucherRequest` (optional `ar_ap_entry` or `currency_code`/`foreign_amount`/`exchange_rate` when booking foreign-currency AR/AP invoices).
- **Rationale**: Keeps VND-only flows 100% backward-compatible (`currency_code = 'VND'`, `exchange_rate = 1`) while enabling exact foreign-currency clearing and automatic `515` (gain) / `635` (loss) calculation in VND.
- **Exact Clearing Rule**: When `alloc_foreign == open_foreign` on an invoice, clear the exact remaining VND (`open_vnd`) on that invoice so rounding never leaves `0.0001` VND residual on a fully settled foreign-currency invoice!
- **Alternatives Considered**: Storing FX gain/loss only in period-end `413` revaluation. Rejected because Vietnamese accounting standards (TT99/TT133) require realized FX differences on settlement (`515`/`635`) at transaction time.
