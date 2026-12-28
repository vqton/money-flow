---
description: "Actionable task list for 008-statutory-policy-params"
---

# Tasks: Effective-Dated Statutory Policy Parameters & Demo Dataset

**Input**: Design documents from `/specs/008-statutory-policy-params/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`

## Phase 1: Migration & Policy Domain

- [x] T001 Create `migrations/control/0004_statutory_policy_params.sql` with `statutory_policy_params` table and idempotent 2025/2026 seed rows (`PIT_PERSONAL_DEDUCTION`, `PIT_DEPENDENT_DEDUCTION`, `VAT_REDUCED_RATE`, `CIT_STANDARD_RATE`, `INSURANCE_BASE_REF_SALARY`, `INSURANCE_CAP_MULTIPLIER`)
- [x] T002 [US1] Create `src/firm/policy_params.rs` (`StatutoryPolicyParamDto`, `CreatePolicyParamRequest`, `ranges_overlap()`, `resolve_policy_value()`, `GET/POST /api/v1/firm/policy-params` with `require_admin` + `operational_audit_logs`) + unit tests; export in `src/firm/mod.rs` and register in `src/lib.rs`

## Phase 2: Date-Aware Payroll Resolution (US2)

- [x] T003 [US2] Add `PayrollPolicy` struct, `calculate_employee_payroll_with_policy()`, and `load_payroll_policy_for_date(&control_pool, period_end)` in `src/payroll/mod.rs` (caps `insurance_base` at `insurance_cap` and uses period-effective PIT deductions); add unit tests comparing 2025 (`11M/4.4M`) vs 2026 (`15.5M/6.2M`) + insurance cap

## Phase 3: Demo Seeder & Frontend UI (US3 + US1)

- [x] T004 [US3] Verify `src/bin/seed_demo_company.rs` runs cleanly with updated migrations and 2026 policy params
- [x] T005 [P] [US1] Add `policyParamsApi` in `frontend/src/api/client.ts` and add `Tham số Pháp lý` tab in `frontend/src/pages/firm/FirmSettingsPage.tsx` (view table + `ADMIN` add-parameter modal with string-mode `Decimal`)

## Phase 4: Verification & Sync

- [x] T006 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `cd frontend; npm test && npm run build`
- [x] T007 Run `/requesting-code-review`, `codegraph sync`, commit & `git sync`
