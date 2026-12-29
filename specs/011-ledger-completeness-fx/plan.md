# Implementation Plan: Subledger Reversal, Asset Disposal, and Multi-Currency Settlement FX

**Branch**: `011-ledger-completeness-fx` | **Date**: 2026-12-29 | **Spec**: [spec.md](file:///d:/money-flow/specs/011-ledger-completeness-fx/spec.md)  
**Input**: Feature specification from `/specs/011-ledger-completeness-fx/spec.md`

## Summary

Complete three core Vietnamese PROD accounting capabilities in the Rust/Actix/PostgreSQL backend:
1. **Atomic Subledger Void & Reversal**: Extend `void_voucher` to reverse linked `inventory_movements` (updating `inventory_balances` under deterministic lock order, blocking negative stock & active AR/AP allocations) and linked `project_costs` (`154`/WIP).
2. **Fixed Asset Disposal / Liquidation**: Add `fixed_asset_disposals` table and `POST /api/v1/assets/{id}/dispose` + `GET /api/v1/assets/disposals` with `211`/`214`/`811` derecognition, optional `111`/`112`/`131` + `711` + `3331` proceeds/VAT, `23505` idempotency, and exclusion from future depreciation.
3. **Multi-Currency AR/AP Settlement & Realized FX (`515`/`635`)**: Extend `ar_ap_ledger`, `ar_ap_allocations`, and treasury receipt/payment + allocation flows to clear foreign-currency invoices at booked VND rates and book realized FX gain (`515`) / loss (`635`) automatically.

## Technical Context

**Language/Version**: Rust (2024 edition)  
**Primary Dependencies**: Actix Web 4, SQLx 0.8 (`PgPool`), `rust_decimal::Decimal`, `chrono`, `serde`, `thiserror`, `tracing`  
**Storage**: PostgreSQL 16+ (two-plane DB-per-client `migrations/client/0022_ledger_completeness_fx.sql`)  
**Testing**: `cargo test` (lib unit tests) + live PostgreSQL `#[ignore]` integration test (`tests/ledger_completeness_fx_integration.rs`)  
**Target Platform**: Windows / Linux native on-premises binary  
**Project Type**: Unified Modular Monolith (`src/accounting_core/`, `src/assets/`, `src/industries/`, `src/treasury/`)  
**Constraints**: Zero-float (`Decimal` + `NUMERIC(18,4)`), non-destructive auditability (`audit_logs` in same tx), deterministic `FOR UPDATE` lock order, `23505` idempotency (`200`/`409`), `cargo clippy --all-targets -- -D warnings`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Financial Safety & Zero-Float Guarantee**: PASS — All FX rates, foreign amounts, asset NBV/proceeds/VAT, and inventory/WIP reversals use `rust_decimal::Decimal` and `NUMERIC(18,4)` / `NUMERIC(18,6)`. Every generated voucher enforces `SUM(debit) == SUM(credit) > 0` and open-period checks.
- **II. Two-Plane Tenant Isolation & Server-Derived Identity**: PASS — All routes resolve client DB via `ActiveClient::resolve` and actor via `AuthenticatedUser`.
- **III. Unified Modular Monolith & Explicit Ownership**: PASS — Reversal stays in `accounting_core::vouchers`, disposal in `assets`, project-cost linkage in `industries`, FX clearing in `treasury`.
- **IV. Backend-First, Contract-Driven & Test-First Delivery**: PASS — Backend endpoints, `docs/api/openapi.yaml`, unit tests, and live PG HTTP contract tests are planned together; frontend is explicitly out of scope per spec A-004.
- **V. Vietnamese Statutory Fidelity & Non-Destructive Auditability**: PASS — No physical deletes; contra movements/WIP rows and `audit_logs` inserted atomically; TT99/TT133 accounts (`211`/`213`, `214`, `811`, `711`, `3331`, `515`, `635`) enforced.

## Project Structure

### Documentation (this feature)

```text
specs/011-ledger-completeness-fx/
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
└── 0022_ledger_completeness_fx.sql

src/
├── accounting_core/
│   └── vouchers.rs          # Subledger void (inventory_movements + project_costs) + active allocation guard
├── industries/
│   └── mod.rs               # Store voucher_id on project_costs insert
├── assets/
│   └── mod.rs               # build_asset_disposal_lines, dispose_fixed_asset, list_asset_disposals
├── treasury/
│   ├── mod.rs               # Multi-currency receipt/payment + 515/635 FX gain/loss + open FX invoice helper
│   └── allocation.rs        # Multi-currency open-invoice & allocation validation
└── lib.rs                   # Register /api/v1/assets/{id}/dispose and /api/v1/assets/disposals

docs/api/openapi.yaml
tests/ledger_completeness_fx_integration.rs
```

## Complexity Tracking

No constitution violations; no new crates or architectural layers introduced.
