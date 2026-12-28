# Implementation Plan: Effective-Dated Statutory Policy Parameters & Demo Dataset

**Branch**: `008-statutory-policy-params` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

## Summary

Move Vietnamese statutory policy parameters (`PIT_PERSONAL_DEDUCTION`, `PIT_DEPENDENT_DEDUCTION`, `VAT_REDUCED_RATE`, `CIT_STANDARD_RATE`, `INSURANCE_BASE_REF_SALARY`, `INSURANCE_CAP_MULTIPLIER`) into Control Plane table `statutory_policy_params` with effective dates, resolve `PayrollPolicy` by `period_end` in `src/payroll/mod.rs`, expose `GET/POST /api/v1/firm/policy-params` (`ADMIN`-guarded) + Firm Settings UI tab, and finalize `src/bin/seed_demo_company.rs`.

## Technical Context

**Language/Version**: Rust 2024 edition, TypeScript 5 / React 19
**Primary Dependencies**: `actix-web = "4"`, `sqlx = "0.8"`, `rust_decimal = "1"`, Ant Design 5, TanStack Query
**Storage**: Control Plane migration `0004_statutory_policy_params.sql` (`NUMERIC(18,4)`)
**Testing**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, Vitest + `npm run build`
**Constraints**: Zero-float `Decimal` only, `403` for non-`ADMIN`, `422` on overlapping date ranges or missing active date, `operational_audit_logs` on parameter changes

## Constitution Check

* **I. Financial Safety & Zero-Float:** PASS — `param_value` stored as `NUMERIC(18,4)` (`Decimal`).
* **II. Two-Plane Tenant Isolation & RBAC:** PASS — `POST` requires `require_admin(&user)`.
* **III. Unified Modular Monolith:** PASS — policy params in `src/firm/policy_params.rs`, consumed by `src/payroll/mod.rs`.
* **IV. Backend-First & Test-First:** PASS — unit tests for date-overlap & 2025-vs-2026 payroll resolution before UI.
* **V. Statutory Fidelity:** PASS — preserves 2025 (`11M/4.4M`) and 2026 (`15.5M/6.2M`, `8%` VAT through `2026-12-31`) rules simultaneously.

## Project Structure

```text
migrations/control/0004_statutory_policy_params.sql
src/
├── firm/
│   ├── mod.rs                      # pub mod policy_params
│   └── policy_params.rs            # DTOs, overlap validator, resolver, GET/POST handlers
├── payroll/mod.rs                  # calculate_employee_payroll_with_policy + period_end lookup
├── lib.rs                          # Register GET/POST /api/v1/firm/policy-params
└── bin/seed_demo_company.rs        # Standardized 2026 Demo Company seeder

frontend/src/
├── api/client.ts                   # policyParamsApi
└── pages/firm/FirmSettingsPage.tsx # "Tham số Pháp lý" tab (view + ADMIN add)
```
