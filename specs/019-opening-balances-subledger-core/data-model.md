# Data Model: `019-opening-balances-subledger-core`

All monetary/quantity fields use `rust_decimal::Decimal` / PostgreSQL `NUMERIC(18,4)` (`exchange_rate` uses `NUMERIC(18,6)`).

## 1. Migration `migrations/client/0023_opening_subledger.sql`
- **`opening_ar_ap_items`**:
  - `id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY`
  - `company_id VARCHAR(20) NOT NULL`
  - `voucher_id BIGINT NOT NULL REFERENCES vouchers(id)`
  - `partner_type VARCHAR(16) NOT NULL CHECK (partner_type IN ('CUSTOMER', 'SUPPLIER'))`
  - `partner_id BIGINT NOT NULL`
  - `account_code VARCHAR(32) NOT NULL`
  - `reference_no VARCHAR(64) NOT NULL DEFAULT ''`
  - `currency_code VARCHAR(8) NOT NULL DEFAULT 'VND'`
  - `exchange_rate NUMERIC(18,6) NOT NULL DEFAULT 1.000000`
  - `debit NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (debit >= 0)`
  - `credit NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (credit >= 0)`
- **`opening_inventory_items`**:
  - `id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY`
  - `company_id VARCHAR(20) NOT NULL`
  - `voucher_id BIGINT NOT NULL REFERENCES vouchers(id)`
  - `warehouse_id BIGINT NOT NULL`
  - `item_id BIGINT NOT NULL`
  - `account_code VARCHAR(32) NOT NULL`
  - `qty_on_hand NUMERIC(18,4) NOT NULL CHECK (qty_on_hand >= 0)`
  - `total_value NUMERIC(18,4) NOT NULL CHECK (total_value >= 0)`

## 2. API DTOs (`src/accounting_core/books.rs`)
- **`OpeningBalancesRequest`**:
  - `posting_date: Option<NaiveDate>`
  - `idempotency_key: Option<String>`
  - `rows: Vec<OpeningBalanceRow>` (non-control GL accounts)
  - `#[serde(default)] ar_ap_items: Vec<OpeningArApItemInput>`
  - `#[serde(default)] inventory_items: Vec<OpeningInventoryItemInput>`
- **`OpeningBalancesSnapshotDto`** (`GET` & `POST` response):
  - `voucher_id: i64`
  - `voucher_number: String`
  - `posting_date: NaiveDate`
  - `replayed: bool`
  - `rows: Vec<OpeningBalanceRow>`
  - `ar_ap_items: Vec<OpeningArApItemDto>`
  - `inventory_items: Vec<OpeningInventoryItemDto>`
