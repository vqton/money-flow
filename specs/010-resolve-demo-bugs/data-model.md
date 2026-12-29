# Data Model: Resolve Demo & Statutory Bugs

## 1. New Table: `payroll_adjustments` (`migrations/client/0021_payroll_adjustments.sql`)

Non-destructive delta payroll adjustment runs preserving immutable `payroll_runs`.

| Column | Type | Constraints | Notes |
|---|---|---|---|
| `id` | `BIGINT GENERATED ALWAYS AS IDENTITY` | `PRIMARY KEY` | Internal PK |
| `company_id` | `VARCHAR(13)` | `NOT NULL` | Tenant MST |
| `period_code` | `VARCHAR(7)` | `NOT NULL` | Target open adjustment period (`YYYY-MM`) |
| `reference_period_code` | `VARCHAR(7)` | `NOT NULL` | Earlier period being corrected (must have `payroll_runs` row) |
| `voucher_id` | `BIGINT` | `NOT NULL REFERENCES vouchers(id)` | Balanced GL adjustment voucher |
| `delta_gross` | `NUMERIC(18,4)` | `NOT NULL DEFAULT 0` | Gross salary delta |
| `delta_employer_ins` | `NUMERIC(18,4)` | `NOT NULL DEFAULT 0` | Employer insurance delta |
| `delta_employee_ins` | `NUMERIC(18,4)` | `NOT NULL DEFAULT 0` | Employee insurance delta |
| `delta_pit` | `NUMERIC(18,4)` | `NOT NULL DEFAULT 0` | PIT (`3335`) delta |
| `delta_net` | `NUMERIC(18,4)` | `NOT NULL DEFAULT 0` | Net payable (`334`) delta |
| `reason` | `VARCHAR(255)` | `NOT NULL` | Statutory/audit reason |
| `idempotency_key` | `VARCHAR(128)` | `NOT NULL` | Replay key |
| `created_by` | `BIGINT` | `NOT NULL` | Server-derived user ID |
| `created_at` | `TIMESTAMPTZ` | `NOT NULL DEFAULT NOW()` | Server timestamp |

- **Unique Index**: `UNIQUE (company_id, idempotency_key)`

## 2. Existing Entities Extended in Behavior

- **Sales Return (`src/trading/sales_return.rs`)**:
  - Reads `company_profile.regime_code`; maps `TT133_2016` -> `5111`, `TT99_2025` -> `521`.
- **VAT Rate Validation (`statutory_policy_params`)**:
  - `VAT_REDUCED_RATE` (`0.0800`, `2025-07-01..=2026-12-31`) queried on `posting_date` whenever `vat_rate == 8%`.
- **Audit Logs (`audit_logs`)**:
  - Exposed read-only via `GET /api/v1/ops/audit-logs` scoped to `company_id`.
