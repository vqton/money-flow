# Implementation Plan: Chặn 1 — Statutory Books & Full TT99/2025 Financial Statements

**Branch**: `003-statutory-books-and-bctc` (working on `main`) | **Date**: 2026-12-23 | **Spec**: [spec.md](./spec.md)

## Summary

Implement the missing statutory books and full Circular 99/2025/TT-BTC financial statement suite in the Rust backend (`src/accounting_core/books.rs`, `src/reporting/{mod.rs,b01_dn.rs,cash_flow.rs,financial_notes.rs}`):
1. `POST/GET /api/v1/accounting/opening-balances` and `GET /api/v1/accounting/general-ledger`.
2. Full `B 01-DN` line codes (`100`..`440`) with non-netting `131`/`331` advances (`312`/`132`), `214*` contra-asset handling, and `opening_amount` (beginning of fiscal year) alongside `closing_amount`.
3. `B 02-DN` `prior_period` comparison column.
4. `B 03-DN` (`GET /api/v1/reports/cash-flow`) Direct Method with exact `opening_cash + net_cash_flow == closing_cash`.
5. `B 09-DN` (`GET /api/v1/reports/financial-notes`) structured notes reconciling with `B 01-DN` and `B 02-DN`.

## Technical Context

**Language/Version**: Rust 2024 (`rustc 1.100.0`)  
**Primary Dependencies**: `actix-web` 4, `sqlx` 0.8, `rust_decimal`, `chrono`, `serde`  
**Storage**: PostgreSQL 16+ (existing `vouchers`, `voucher_lines`, `ar_ap_ledger`, `accounting_periods`, `company_profile`, `inventory_balances`, `audit_logs` — no new migrations needed)  
**Testing**: `cargo test` (unit) + `tests/reporting_integration.rs` & `tests/period_closing_integration.rs` (`-- --ignored`)  
**Constraints**: Zero-float `Decimal` only, parameterized SQL (`$1..$N`), `company_id` tenant isolation, keep each `.rs` file <= 500 production lines by extracting focused submodules (`books.rs`, `b01_dn.rs`, `cash_flow.rs`, `financial_notes.rs`).

## Constitution Check

- **I. Financial Safety & Zero-Float Guarantee:** PASS — all report aggregations, proportional cash-flow allocations, and opening-balance checks use `rust_decimal::Decimal`.
- **II. Two-Plane Tenant Isolation:** PASS — every endpoint resolves via `ActiveClient::resolve` and filters by `company_id = $1`.
- **III. Unified Modular Monolith:** PASS — books live in `src/accounting_core/books.rs`; statutory statements live in `src/reporting/`.
- **IV. Backend-First & Contract-Driven:** PASS — `docs/api/openapi.yaml` and live PostgreSQL integration tests updated in the same wave.
- **V. Vietnamese Statutory Fidelity:** PASS — `B 01-DN` enforces non-netting `131`/`331` per TT99/2025 & VAS 21, `B 03-DN` enforces Direct Method cash reconciliation per VAS 24.

## Project Structure

```text
src/
├── accounting_core/
│   ├── mod.rs                 # pub mod books;
│   └── books.rs               # opening-balances + general-ledger (NKC & Sổ cái)
├── reporting/
│   ├── mod.rs                 # vat_summary, income_statement (+ prior_period), dashboard_kpis
│   ├── b01_dn.rs              # Full B 01-DN (line codes, non-netting 131/331, opening_amount)
│   ├── cash_flow.rs           # B 03-DN Direct Method
│   └── financial_notes.rs     # B 09-DN Thuyết minh BCTC
└── lib.rs                     # Register all 5 new/updated routes

docs/api/openapi.yaml          # Document all new/extended endpoints & schemas
tests/reporting_integration.rs # PG tests for opening-balances, GL, B01, B02, B03, B09
```
