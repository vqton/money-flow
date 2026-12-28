# Research: Effective-Dated Statutory Policy Parameters

## Decisions

1. **Control-Plane Storage (`migrations/control/0004_statutory_policy_params.sql`):**
   - **Decision:** Store statutory policy parameters in the Firm Control Plane (`statutory_policy_params`) rather than duplicating them per client DB.
   - **Rationale:** Tax rates (`VAT_REDUCED_RATE`, `CIT_STANDARD_RATE`), PIT family deductions (`11M/4.4M` in 2025, `15.5M/6.2M` in 2026), and insurance base reference salary (`2,340,000` * `20` = `46,800,000` cap) are national Vietnamese law, shared identically across all firm clients.

2. **Date-Range Overlap Prevention:**
   - **Decision:** Validate `[effective_from, COALESCE(effective_to, '9999-12-31')]` overlap in SQL inside `POST /api/v1/firm/policy-params` (`FOR UPDATE` on `param_key` rows) before inserting, returning `422` on overlap.
   - **Rationale:** Avoids requiring `btree_gist` PostgreSQL extension while guaranteeing zero overlapping effective windows.

3. **Payroll Integration (`src/payroll/mod.rs`):**
   - **Decision:** Add `PayrollPolicy { personal_deduction, dependent_deduction, insurance_cap }` parameter to `calculate_employee_payroll_with_policy(...)`, keeping `calculate_employee_payroll(...)` as a thin 2026 default wrapper for pure unit tests. `run_payroll` resolves `PayrollPolicy` from `control_pool` for `period_end`.
   - **Rationale:** Pure calculation remains deterministic and unit-testable without DB, while `run_payroll` obeys historical/current law by period date.
