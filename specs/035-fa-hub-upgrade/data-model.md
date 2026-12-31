# Data Model: Fixed Assets Hub Upgrade (`035-fa-hub-upgrade`)

## 1. Database Schema (`migrations/client/0027_asset_depreciation_lines.sql`)

### Table: `asset_depreciation_lines` (New, Append-Only)
| Column | Type | Constraints | Notes |
|---|---|---|---|
| `id` | `BIGINT GENERATED ALWAYS AS IDENTITY` | `PRIMARY KEY` | Internal PK |
| `company_id` | `VARCHAR(20)` | `NOT NULL` | Tenant isolation (`MST`) |
| `run_id` | `BIGINT` | `NOT NULL REFERENCES asset_depreciation_runs(id)` | Parent period run |
| `asset_id` | `BIGINT` | `NOT NULL REFERENCES fixed_assets(id)` | Depreciated asset |
| `period_code` | `VARCHAR(16)` | `NOT NULL` | e.g. `2026-12` |
| `expense_account` | `VARCHAR(32)` | `NOT NULL` | Snapshot at run time (`641`/`642`/`627`) |
| `opening_accumulated` | `NUMERIC(18,4)` | `NOT NULL CHECK (>= 0)` | Before this period's charge |
| `depreciation_amount` | `NUMERIC(18,4)` | `NOT NULL CHECK (>= 0)` | Charge posted in this period |
| `closing_accumulated` | `NUMERIC(18,4)` | `NOT NULL CHECK (>= opening_accumulated)` | After this period's charge |
| `remaining_nbv` | `NUMERIC(18,4)` | `NOT NULL CHECK (>= 0)` | `original_cost - closing_accumulated` |
| `created_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT NOW()` | Server timestamp |

- **Unique Constraint**: `UNIQUE (company_id, period_code, asset_id)`
- **Immutability Trigger**: `trg_asset_dep_lines_immutable BEFORE UPDATE OR DELETE` calling `fn_deny_run_mutation()`.

## 2. Backend DTOs (`src/assets/`)

### `CreateFixedAssetRequest` (Extended)
- Existing: `code`, `name`, `asset_account?`, `accum_account?`, `expense_account?`, `original_cost`, `useful_life_months`, `start_date`
- New: `opening_accumulated_depreciation: Option<Decimal>` (default `0.0000`, validated `>= 0 && <= original_cost`)

### `PatchFixedAssetRequest` (New)
- `name: Option<String>` (trimmed, `1..=255` chars if provided)
- `expense_account: Option<String>` (trimmed, non-empty if provided)
- `is_active: Option<bool>`
- Validation: at least one field must be `Some(_)`; target asset must not exist in `fixed_asset_disposals` (`422 ASSET_ALREADY_DISPOSED`).

### `DepreciationScheduleLineDto` (New)
- `id`, `run_id`, `asset_id`, `asset_code`, `asset_name`, `original_cost`, `period_code`, `expense_account`, `opening_accumulated`, `depreciation_amount`, `closing_accumulated`, `remaining_nbv`, `voucher_id`, `voucher_number`

### `FixedAssetDetailDto` (New)
- `asset: FixedAssetDto`
- `depreciation_history: Vec<DepreciationScheduleLineDto>`
- `disposal: Option<FixedAssetDisposalDto>`
