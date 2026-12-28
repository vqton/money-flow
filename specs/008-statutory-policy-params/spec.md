# Feature Specification: Effective-Dated Statutory Policy Parameters & Demo Dataset

**Feature Branch**: `008-statutory-policy-params`

**Created**: 2026-12-28

**Status**: Draft

**Input**: User description: "Statutory Policy Parameters (PIT deductions, 8% VAT window, CIT rate, BHXH salary cap) + Demo Company Dataset"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Manage Effective-Dated Statutory Policy Parameters (Priority: P1)

As a firm administrator (`ADMIN`), I want to view and configure Vietnamese statutory policy parameters with effective date ranges (`effective_from`, `effective_to`) in Control Plane settings so tax and payroll rules update cleanly when the Government issues a new Decree/Resolution without redeploying binaries or breaking historical periods.

**Why this priority**: Vietnamese PIT family deductions (`11M/4.4M` -> `15.5M/6.2M` in 2026), 8% VAT extensions (`NQ 204/2025/QH15` through `2026-12-31`), and base/reference salary caps change periodically by law; hardcoding them forces code edits and corrupts historical recalculations.

**Independent Test**: Updating or adding a policy parameter row with `effective_from = 2026-01-01` as `ADMIN` persists and returns via API/UI, while `ACCOUNTANT` / `CHIEF_ACCOUNTANT` receive `403 Forbidden` on edits.

**Acceptance Scenarios**:

1. **Given** an `ADMIN` user, **When** they list statutory policy parameters, **Then** the system displays seeded 2025 and 2026 rules (`PIT_PERSONAL_DEDUCTION`, `PIT_DEPENDENT_DEDUCTION`, `VAT_REDUCED_RATE`, `CIT_STANDARD_RATE`, `INSURANCE_BASE_REF_SALARY`, `INSURANCE_CAP_MULTIPLIER`) with exact decimal values and effective date ranges.
2. **Given** an `ADMIN` user adding a new effective-dated parameter (e.g. a future 2027 PIT deduction), **When** saved, **Then** it is validated (`value >= 0`, `effective_to >= effective_from` if set, no overlapping active range for the same parameter key) and audited in `operational_audit_logs`.
3. **Given** a non-`ADMIN` user, **When** they attempt to create or modify a policy parameter, **Then** the system rejects with `403 Forbidden`.

---

### User Story 2 - Resolve Policy Parameters by Transaction / Period Date (Priority: P1)

As a payroll or tax accountant, I want payroll PIT deductions, BHXH insurance salary capping, and VAT/CIT defaults to resolve automatically using the transaction or period end date so 2025 payroll/tax runs obey 2025 law (`11M / 4.4M`) and 2026 runs obey 2026 law (`15.5M / 6.2M`, `8%` VAT through `2026-12-31`).

**Why this priority**: Ensures historical audit integrity when re-checking or running prior-year periods alongside current-year operations.

**Independent Test**: Running `calculate_employee_payroll` for a `2025-12` period date uses `11,000,000` / `4,400,000`, while `2026-12` uses `15,500,000` / `6,200,000` and caps `insurance_base` at `20 * base_ref_salary`.

**Acceptance Scenarios**:

1. **Given** seeded effective-dated parameters, **When** payroll runs for `2026-12`, **Then** PIT uses `15,500,000` personal and `6,200,000` dependent deductions and caps `insurance_salary` at `20 * INSURANCE_BASE_REF_SALARY`.
2. **Given** a period date outside `VAT_REDUCED_RATE`'s `[effective_from, effective_to]` window, **When** querying active VAT options, **Then** the temporary `8%` rate is flagged as expired for that date.

---

### User Story 3 - Repeatable 2026 Vietnamese SME Demo Company Seeder (Priority: P2)

As a firm owner or QA engineer, I want an idempotent CLI seeder that provisions a realistic 2026 Vietnamese SME (`0109998888`, `TT 99/2025/TT-BTC`) with balanced opening balances, master data, and open-period transactions so live demos and UAT test real statutory workflows immediately.

**Why this priority**: Eliminates blank-screen demos and guarantees every exported XML/Excel/Print artifact has realistic, balanced numbers.

**Independent Test**: Running the seeder CLI creates/resets `accounting_client_0109998888` idempotently with balanced `B 01-DN` (`2,009,000,000` VND), closed `2026-11`, and open `2026-12` transactions.

**Acceptance Scenarios**:

1. **Given** a running Control Plane and PostgreSQL instance, **When** the operator executes the demo seeder CLI, **Then** client `0109998888` is provisioned as `ACTIVE` with balanced opening balances (`Assets == Liabilities + Equity`), 3 employees across 2026 PIT brackets, fixed assets, prepaid expenses, and `2026-12` purchase/sale/expense vouchers.

---

### Edge Cases

- **Overlapping Effective Ranges**: Creating a parameter whose `[effective_from, effective_to]` overlaps an existing row for the same `param_key` MUST fail with `422`.
- **Missing Parameter Fallback**: If no policy row covers a requested date, system MUST fail explicitly (`422`) rather than silently inventing a tax rate.
- **Zero-Float Guarantee**: All policy values (`15500000`, `0.08`, `0.20`) MUST be stored as `NUMERIC(18,4)` / `rust_decimal::Decimal`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST store effective-dated statutory policy parameters (`param_key`, `param_value`, `effective_from`, `effective_to`, `legal_basis`, `description`) in the Firm Control Plane with `NUMERIC(18,4)` precision.
- **FR-002**: System MUST seed standard 2025 and 2026 Vietnamese statutory parameters (`PIT_PERSONAL_DEDUCTION`, `PIT_DEPENDENT_DEDUCTION`, `VAT_REDUCED_RATE`, `CIT_STANDARD_RATE`, `INSURANCE_BASE_REF_SALARY`, `INSURANCE_CAP_MULTIPLIER`).
- **FR-003**: System MUST expose `GET /api/v1/firm/policy-params` (authenticated, optional `as_of` date filter) and `POST /api/v1/firm/policy-params` (`ADMIN` only, overlap-checked, audited).
- **FR-004**: Payroll engine MUST resolve `PIT_PERSONAL_DEDUCTION`, `PIT_DEPENDENT_DEDUCTION`, and `INSURANCE_BASE_REF_SALARY * INSURANCE_CAP_MULTIPLIER` for the payroll period's end date instead of hardcoding values.
- **FR-005**: System MUST provide an idempotent CLI seeder for Demo Company `0109998888` aligned with 2026 `TT 99/2025/TT-BTC` and `15.5M/6.2M` PIT rules.

### Key Entities

- **StatutoryPolicyParam**: Control-plane record (`id`, `param_key`, `param_value: Decimal`, `effective_from: Date`, `effective_to: Option<Date>`, `legal_basis`, `description`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Payroll calculation automatically switches between `11M/4.4M` (2025) and `15.5M/6.2M` (2026) based purely on period date, verified by unit tests.
- **SC-002**: `ADMIN` can view and add non-overlapping statutory policy parameters in Firm Settings UI; non-admins receive `403`.
- **SC-003**: Demo Company `0109998888` seeds cleanly in one CLI run with balanced `B 01-DN` and ready-to-close `2026-12` period.
