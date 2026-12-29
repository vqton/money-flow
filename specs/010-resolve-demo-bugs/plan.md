# Implementation Plan: Resolve Demo & Statutory Bugs

**Branch**: `010-resolve-demo-bugs` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

Resolve all 10 findings in `docs/demo/BUGS.md` across 3 prioritized vertical slices:
- **Slice 1 (P1 — Core Statutory & Visibility):** Regime-aware `sales-returns` (`5111` for `TT133_2016`, `521` for `TT99_2025`), `list_trading_purchases` multi-line invoice support, `GET /api/v1/ops/audit-logs`, and wiring `GeneralLedgerPage.tsx`, `ClientAuditPage.tsx` to live APIs.
- **Slice 2 (P2 — Policy & Reporting/Nav):** Effective-dated `VAT_REDUCED_RATE` enforcement (`0.0800` valid through `2026-12-31`), non-destructive `payroll_adjustments` (`POST/GET /api/v1/payroll/adjustments`), Construction/Services navigation wiring, and `B 03-DN` Cash Flow tab wiring in `FinancialStatementsPage.tsx`.
- **Slice 3 (P3 — Layout & Seeder Hygiene):** Responsive `1280x800` Dashboard KPI/header polish and refactoring `src/bin/seed_demo_company.rs` to post business data through validated Actix API routes.

## Technical Context

**Language/Version**: Rust 2024 edition; TypeScript 5 / React 19
**Primary Dependencies**: Actix Web 4, SQLx 0.8, `rust_decimal::Decimal`, Ant Design 5, TanStack Query, Vite 6
**Storage**: PostgreSQL 16+ (control DB + per-client DBs `accounting_client_<mst>`)
**Testing**: `cargo test` + `cargo test -- --include-ignored --test-threads=1`, `npm test` (Vitest) + `npm run build`, `cargo run --bin demo_gate`, live `browser` subagent verification
**Target Platform**: Windows / Linux on-premises server + browser SPA
**Project Type**: Unified Modular Monolith (`src/` + `migrations/`) + `frontend/` SPA
**Constraints**: Zero-float `Decimal` / `NUMERIC(18,4)`, non-destructive auditability (`payroll_runs` untouched), `ActiveClient::resolve` isolation, `401`/`201->200`/`422` HTTP contract tests

## Constitution Check

- **I. Financial Safety & Zero-Float:** Passed — all payroll adjustment deltas, VAT checks, and GL postings use `rust_decimal::Decimal` and `NUMERIC(18,4)`.
- **II. Two-Plane Tenant Isolation:** Passed — `VAT_REDUCED_RATE` reads from Control Plane `statutory_policy_params`; client data uses `ActiveClient::resolve` and `company_id`.
- **III. Unified Modular Monolith:** Passed — changes stay within `firm/`, `trading/`, `payroll/`, `ops/`, `reporting/`, and `frontend/src/pages/`.
- **IV. Backend-First & Test-First:** Passed — backend endpoints, migrations, and Rust contract tests land before frontend wiring and Vitest DOM tests.
- **V. Vietnamese Statutory Fidelity:** Passed — `TT133_2016` (`5111`) vs `TT99_2025` (`521`), NQ 204/2025 (`8%` VAT expiry `2026-12-31`), and immutable `payroll_runs`.

## Project Structure

### Documentation (this feature)

```text
specs/010-resolve-demo-bugs/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── openapi-delta.yaml
└── checklists/
    └── requirements.md
```

### Source Code (repository root)

```text
migrations/client/
└── 0021_payroll_adjustments.sql

src/
├── firm/policy_params.rs          # validate_vat_rate_for_date()
├── trading/
│   ├── mod.rs                     # list_trading_purchases + VAT_REDUCED_RATE
│   ├── purchase_invoice.rs        # VAT_REDUCED_RATE
│   └── sales_return.rs            # TT133 5111 vs TT99 521 + VAT_REDUCED_RATE
├── payroll/
│   ├── mod.rs                     # pub mod adjustments
│   └── adjustments.rs             # POST/GET /api/v1/payroll/adjustments
├── ops/mod.rs                     # GET /api/v1/ops/audit-logs
└── bin/seed_demo_company.rs       # API-driven seeding via Actix service

frontend/src/
├── api/client.ts                  # auditLogs, cashFlow, payrollAdjustments
├── App.tsx & WorkspacePage.tsx    # Construction/Services nav + header layout
└── pages/
    ├── WorkspacePage.tsx          # Dashboard 1280x800 KPI layout
    ├── gl/GeneralLedgerPage.tsx   # Live accounts + general-ledger query
    ├── ops/ClientAuditPage.tsx    # Live audit-logs query
    ├── payroll/PayrollPage.tsx    # Payroll adjustments UI
    └── reporting/FinancialStatementsPage.tsx  # Live B 03-DN Cash Flow tab
```

**Structure Decision**: Keep existing Unified Modular Monolith + `frontend/` React SPA layout; add one client migration (`0021_payroll_adjustments.sql`) and extend existing domain modules.
