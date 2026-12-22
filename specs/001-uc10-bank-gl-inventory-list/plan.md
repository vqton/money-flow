# Implementation Plan: UC-10 Bank Account GL Derivation & Inventory Movements List

**Branch**: `001-uc10-bank-gl-inventory-list` (working on `main`) | **Date**: 2026-12-22 | **Spec**: [spec.md](./spec.md)

## Summary

Complete `UC-10` (`bank_account_id` GL derivation in `record_customer_receipt` and `record_supplier_payment` inside `src/treasury/mod.rs`), add `GET /api/v1/trading/movements` in `src/trading/mod.rs` (registered in `src/lib.rs`, documented in `docs/api/openapi.yaml`), and update legacy PostgreSQL integration tests (`wave_10_9`, `wave_10_7`) to close `5xx..8xx` P&L accounts via `closing-entries` before `close`.

## Technical Context

**Language/Version**: Rust 2024 edition (`rustc 1.100.0`)  
**Primary Dependencies**: `actix-web` 4, `sqlx` 0.8, `rust_decimal`, `chrono`, `serde`, `tracing`  
**Storage**: PostgreSQL 16+ (two-plane: Firm Control DB + per-client `accounting_client_<mst>`)  
**Testing**: `cargo test` (unit) + `cargo test --test <suite> -- --ignored` (live PostgreSQL)  
**Target Platform**: Windows 10/11 / Linux native on-premises server  
**Project Type**: Unified Modular Monolith (`src/`) + React/Vite SPA (`frontend/`, untouched in this wave)  
**Performance Goals**: Single-transaction posting, bounded list queries (`LIMIT 200`)  
**Constraints**: Zero-float `Decimal` only, parameterized SQL (`$1..$N`), `company_id` tenant scoping, idempotency before period lock  
**Scale/Scope**: 3 focused backend slices (`src/treasury/mod.rs`, `src/trading/mod.rs`, `src/lib.rs`, `docs/api/openapi.yaml`, 3 integration test files)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Financial Safety & Zero-Float Guarantee:** PASS — all quantities/amounts remain `rust_decimal::Decimal` / `NUMERIC(18,4)`; `post_voucher_in_tx` enforces double-entry balance and open-period checks.
- **II. Two-Plane Tenant Isolation & Server-Derived Identity:** PASS — `ActiveClient::resolve` + `bank_accounts` and `inventory_movements` queries strictly filter by `company_id = $1`; cross-tenant `bank_account_id` returns `404`.
- **III. Unified Modular Monolith & Explicit Ownership:** PASS — treasury changes stay in `src/treasury/mod.rs`, trading movement list stays in `src/trading/mod.rs`.
- **IV. Backend-First, Contract-Driven & Test-First Delivery:** PASS — OpenAPI (`docs/api/openapi.yaml`) and unit + PG tests updated alongside backend endpoints before Wave 10.17 frontend alignment.
- **V. Vietnamese Statutory Fidelity & Non-Destructive Auditability:** PASS — `bank_accounts.gl_account_code` validated (`111*`/`112*`); `wave_10_9`/`wave_10_7` updated to execute statutory `closing-entries` (`911 -> 4212`) rather than weakening period-close checks.

*Post-Design Re-Check:* PASS — no schema changes or constitutional exceptions required.

## Project Structure

### Documentation (this feature)

```text
specs/001-uc10-bank-gl-inventory-list/
├── plan.md              # This file (/speckit-plan command output)
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
└── contracts/
    └── openapi-delta.yaml
```

### Source Code (repository root)

```text
src/
├── lib.rs               # Register trading::list_inventory_movements
├── treasury/
│   └── mod.rs           # UC-10 bank_account_id GL derivation + unit tests
└── trading/
    └── mod.rs           # GET /api/v1/trading/movements

docs/api/
└── openapi.yaml         # Updated request/response contracts

tests/
├── ar_ap_allocation_integration.rs  # UC-10 PG integration assertions
├── trading_gl_integration.rs        # /trading/movements + wave_10_9 closing-entries sync
└── db_integrity.rs                  # wave_10_7 closing-entries sync
```
