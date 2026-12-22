# Data Model: UC-10 & Inventory Movements List

No new database migrations are required. Existing client-plane tables reused:

## 1. `bank_accounts` (Existing)
- `id`: `BIGSERIAL PRIMARY KEY`
- `company_id`: `TEXT NOT NULL` (tenant isolation key)
- `account_number`: `TEXT NOT NULL`
- `bank_name`: `TEXT NOT NULL`
- `gl_account_code`: `TEXT NOT NULL` (must start with `111` or `112`)

## 2. `inventory_movements` (Existing)
- `id`: `BIGSERIAL PRIMARY KEY`
- `company_id`: `TEXT NOT NULL`
- `warehouse_id`: `BIGINT NOT NULL` -> `warehouses(id)`
- `item_id`: `BIGINT NOT NULL` -> `items(id)`
- `voucher_id`: `BIGINT NULL` -> `vouchers(id)` (`NULL` for inter-warehouse transfers)
- `movement_type`: `TEXT NOT NULL` (`RECEIPT`, `ISSUE`, `RETURN_OUT`, `RETURN_IN`, `TRANSFER_OUT`, `TRANSFER_IN`)
- `movement_date`: `DATE NOT NULL`
- `qty`: `NUMERIC(18,4) NOT NULL` (`Decimal`)
- `unit_cost`: `NUMERIC(18,4) NOT NULL` (`Decimal`)
- `total_value`: `NUMERIC(18,4) NOT NULL` (`Decimal`)

## 3. Request / Response DTOs
- `CustomerReceiptRequest` / `SupplierPaymentRequest`: add `bank_account_id: Option<i64>` (`#[serde(default)]`).
- `InventoryMovementSummaryDto`: `id`, `movement_date`, `movement_type`, `voucher_id`, `voucher_number`, `warehouse_id`, `warehouse_name`, `item_id`, `item_sku`, `item_name`, `qty`, `unit_cost`, `total_value`, `status`.
