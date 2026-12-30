# Implementation Plan: Opening Balance & Subledger Cutover Core (Backend)

**Branch**: `019-opening-balances-subledger-core` | **Date**: 2026-12-30 | **Spec**: [spec.md](./spec.md) | **BRD**: [brd.md](./brd.md)

## Summary

Upgrade `src/accounting_core/books.rs` (`POST` & `GET /api/v1/accounting/opening-balances`) and add client migration `migrations/client/0023_opening_subledger.sql` so opening cutovers atomically post GL rows alongside partner-level AR/AP (`131`/`331` -> `ar_ap_ledger`) and warehouse/item-level Inventory (`15x` -> `inventory_balances` + `inventory_movements`), enforce `422 CONTROL_ACCOUNT_REQUIRES_SUBLEDGER` on naked `131`/`331`/`15x` GL rows, support `200`/`409` idempotency, and support non-destructive `FULL_REVERSAL` replacement when no downstream activity exists.

## Technical Context

**Language/Version**: Rust 2024 edition  
**Primary Dependencies**: Actix Web 4, SQLx 0.8 (PostgreSQL), `rust_decimal::Decimal`, `serde_json`  
**Storage**: PostgreSQL (`migrations/client/0023_opening_subledger.sql` + existing `vouchers`, `voucher_lines`, `ar_ap_ledger`, `inventory_balances`, `inventory_movements`, `audit_logs`)  
**Testing**: Unit tests (`cargo test --lib`), live PostgreSQL integration test (`tests/opening_subledger_integration.rs`), `cargo clippy --all-targets -- -D warnings`  
**Target Platform**: Linux / Windows server  
**Project Type**: Backend core module (`src/accounting_core/books.rs`)  
**Constraints**: Zero floats (`Decimal` / `NUMERIC(18,4)`), `BEGIN` transaction with `accounting_periods FOR UPDATE` before `inventory_balances FOR UPDATE`, no physical deletes, `23505` idempotency handling (`200`/`409`)

## Constitution Check

- **I. Financial Safety & Zero-Float Guarantee:** PASS — `Decimal` only, `SUM(Dr) == SUM(Cr) > 0`, closed period `422`.
- **II. Two-Plane Tenant Isolation:** PASS — Uses `ActiveClient::resolve` and `company_id` binding on all queries.
- **III. Unified Modular Monolith:** PASS — Contained within `src/accounting_core/books.rs` + `migrations/client/0023_opening_subledger.sql` + `docs/api/openapi.yaml`.
- **IV. Backend-First, Contract-Driven & Test-First Delivery:** PASS — Backend + `openapi.yaml` + live PG integration test (`tests/opening_subledger_integration.rs`) verified before any frontend work.
- **V. Vietnamese Statutory Fidelity & Non-Destructive Auditability:** PASS — Replacement uses `FULL_REVERSAL` (`REVERSED`), never `DELETE`, with `OPENING_BALANCES` audit log.

## Project Structure

```text
migrations/client/
└── 0023_opening_subledger.sql                 # opening_ar_ap_items + opening_inventory_items
src/accounting_core/
├── books.rs                                   # DTOs, control-account guard, subledger rollup, replacement, unit tests
└── mod.rs                                     # (unchanged exports)
docs/api/
└── openapi.yaml                               # Updated OpeningBalancesRequest & OpeningBalancesSnapshotDto
tests/
└── opening_subledger_integration.rs           # Live PG TDD tests (cutover, reconciliation, 422, 200/409, replacement)
```

## Complexity Tracking

No Constitution violations.
