# Implementation Plan: Chặn 2 (2A..2C) — Statutory Master Data, E-Invoices, Fixed Assets, Payroll, CIT & FX Revaluation

**Branch**: `004-core-subsystems-2a-2c` (working on `main`) | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

## Summary

Complete the remaining Vietnamese statutory master data, subledgers, and period-end accounting cycles in 3 incremental slices (`2A`, `2B`, `2C`):
1. **2A (`0015_master_data_and_einvoice.sql`):** Regime-aware COA (`TT99_2025` vs `TT133_2016`), `uoms`, `employees`, `departments`, `exchange_rates`, e-invoice columns on `vouchers` + `GET /api/v1/tax/vat-ledger`, and Direct Cash/Bank vouchers (`POST /api/v1/treasury/cash/transactions`).
2. **2B (`0016_fixed_assets_and_prepaid.sql`):** Fixed Assets (`211`/`214`) and Prepaid Expenses (`242`) CRUD + idempotent monthly depreciation/amortization (`POST /api/v1/assets/depreciate-period`, `POST /api/v1/assets/amortize-period`).
3. **2C (`0017_payroll_and_cit.sql`):** Payroll & Insurance (`334`/`338`/`3335`), CIT Provision (`8211`/`3334`), and Period-End FX Revaluation (`413` per VAS 10).

## Technical Context

**Language/Version**: Rust 2024 (`rustc 1.100.0`)  
**Primary Dependencies**: `actix-web` 4, `sqlx` 0.8, `rust_decimal`, `chrono`, `serde`  
**Storage**: PostgreSQL 16+ (3 new client migrations `0015..0017`)  
**Testing**: `cargo test` (unit) + `tests/subsystems_2a_2c_integration.rs` (`-- --ignored`)  
**Constraints**: Zero-float `Decimal` (`NUMERIC(18,4)`), parameterized SQL (`$1..$N`), `company_id` tenant isolation, all GL mutations via `post_voucher_in_tx` inside `ensure_open_period`, immutable `audit_logs`, each `.rs` file <= 500 production lines.

## Constitution Check

- **I. Financial Safety & Zero-Float Guarantee:** PASS — depreciation, amortization, payroll insurance/PIT, CIT (`20%`), and FX revaluation use `rust_decimal::Decimal` (`round_dp(4)` / VND integer rounding where specified) and post balanced vouchers via `post_voucher_in_tx`.
- **II. Two-Plane Tenant Isolation:** PASS — all new tables carry `company_id` and resolve via `ActiveClient::resolve`.
- **III. Unified Modular Monolith:** PASS — cohesive modules (`treasury/master_data.rs`, `assets/mod.rs`, `payroll/mod.rs`, `reporting/tax_ledger.rs`, `accounting_core/fx.rs`).
- **IV. Backend-First & Contract-Driven:** PASS — migrations, OpenAPI, unit tests, and live PG integration tests delivered together.
- **V. Vietnamese Statutory Fidelity:** PASS — `TT133_2016` vs `TT99_2025` COA separation, NĐ 123/2020 e-invoice fields, VAS 03/04/10/17/21 compliance.

## Project Structure

```text
migrations/client/
├── 0015_master_data_and_einvoice.sql
├── 0016_fixed_assets_and_prepaid.sql
└── 0017_payroll_and_cit.sql

src/
├── accounting_core/
│   ├── foundation.rs        # default_coa_seed_for_regime(regime_code)
│   └── fx.rs                # exchange_rates + period-end FX revaluation (413)
├── treasury/
│   └── master_data.rs       # uoms, employees, departments, direct cash/bank transactions
├── assets/
│   └── mod.rs               # fixed_assets, prepaid_expenses, depreciate/amortize runs
├── payroll/
│   └── mod.rs               # payroll_runs, BHXH/BHYT/BHTN/KPCD, PIT 3335, 334
├── reporting/
│   └── tax_ledger.rs        # GET /api/v1/tax/vat-ledger + POST /api/v1/tax/cit-provision
└── lib.rs                   # Register all new modules & routes
```
