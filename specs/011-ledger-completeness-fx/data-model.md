# Data Model: Subledger Reversal, Asset Disposal, and Multi-Currency Settlement FX

**Feature**: `011-ledger-completeness-fx`  
**Migration**: `migrations/client/0022_ledger_completeness_fx.sql`

## Schema Changes

### 1. `project_costs` (Extension)
- `voucher_id BIGINT NULL REFERENCES vouchers(id)` — links each WIP project cost entry to its GL voucher for atomic contra reversal.
- Index: `idx_project_costs_company_voucher ON project_costs (company_id, voucher_id) WHERE voucher_id IS NOT NULL`.

### 2. `fixed_assets` & `fixed_asset_disposals`
- `fixed_assets`:
  - `disposed_at DATE NULL` — recorded disposal date when `is_active = FALSE` via disposal.
- `fixed_asset_disposals` (new table):
  - `id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY`
  - `company_id VARCHAR(20) NOT NULL`
  - `asset_id BIGINT NOT NULL REFERENCES fixed_assets(id)`
  - `disposal_date DATE NOT NULL`
  - `period_code VARCHAR(16) NOT NULL`
  - `reason TEXT NOT NULL`
  - `original_cost NUMERIC(18,4) NOT NULL`
  - `accumulated_depreciation NUMERIC(18,4) NOT NULL`
  - `net_book_value NUMERIC(18,4) NOT NULL`
  - `proceeds_amount NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (proceeds_amount >= 0)`
  - `vat_rate NUMERIC(6,4) NOT NULL DEFAULT 0.0000 CHECK (vat_rate >= 0)`
  - `vat_amount NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (vat_amount >= 0)`
  - `settlement_account VARCHAR(32) NULL`
  - `voucher_id BIGINT NOT NULL REFERENCES vouchers(id)`
  - `idempotency_key VARCHAR(128) NOT NULL`
  - `created_by BIGINT NOT NULL`
  - `created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()`
  - Constraints: `UNIQUE (company_id, asset_id)`, `UNIQUE (company_id, idempotency_key)`

### 3. `ar_ap_ledger` & `ar_ap_allocations` (Multi-Currency Extension)
- `ar_ap_ledger`:
  - `currency_code VARCHAR(8) NOT NULL DEFAULT 'VND'`
  - `foreign_amount NUMERIC(18,4) NULL CHECK (foreign_amount IS NULL OR foreign_amount > 0)`
  - `exchange_rate NUMERIC(18,6) NOT NULL DEFAULT 1.000000 CHECK (exchange_rate > 0)`
- `ar_ap_allocations`:
  - `foreign_amount NUMERIC(18,4) NULL CHECK (foreign_amount IS NULL OR foreign_amount > 0)`
  - `realized_fx_diff NUMERIC(18,4) NOT NULL DEFAULT 0.0000` (signed: `> 0` gain on receipt / loss on payment, or stored explicitly as VND settlement − VND booked)

## State Transitions

```mermaid
stateDiagram-v2
    [*] --> ACTIVE: create_fixed_asset
    ACTIVE --> ACTIVE: depreciate_period
    ACTIVE --> DISPOSED: dispose_fixed_asset (is_active=false, disposed_at set)
    DISPOSED --> [*]: excluded from depreciate_period
```
