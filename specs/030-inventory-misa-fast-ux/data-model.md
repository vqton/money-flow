# Data Model: Inventory Module UX & Multi-Line Warehouse Operations

**Feature**: `030-inventory-misa-fast-ux` | **Date**: 2026-12-30

No new SQL migrations required; queries and writes `inventory_balances`, `inventory_movements`, `vouchers`, `voucher_lines`, and `audit_logs`.

## Entities

### `InventoryBalanceDto` (`GET /api/v1/trading/inventory-balances`)
- `warehouse_id: i64`, `warehouse_code: String`, `warehouse_name: String`
- `item_id: i64`, `item_sku: String`, `item_name: String`, `uom: String`
- `qty_on_hand: Decimal`, `avg_unit_cost: Decimal`, `total_value: Decimal`

### `InventoryVoucherRequest` (`POST /api/v1/trading/inventory-vouchers`)
- `movement_type`: `"RECEIPT"` | `"ISSUE"` | `"TRANSFER"`
- `warehouse_id: i64` (source/target warehouse; must exist)
- `to_warehouse_id: Option<i64>` (required when `TRANSFER`, must differ from `warehouse_id`)
- `counterpart_account_code: Option<String>` (required when `RECEIPT` or `ISSUE`, must be `is_detail = true` in `chart_of_accounts`)
- `posting_date: NaiveDate`
- `description: String` (non-empty)
- `idempotency_key: String` (non-empty)
- `lines: Vec<InventoryVoucherLineInput>` (`len >= 1`): `item_id`, `qty (> 0)`, `unit_cost (Option<Decimal>, required >= 0 for RECEIPT)`
