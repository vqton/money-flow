# Implementation Plan: Regime-Aware Statutory Reports, Tax Finalization XML, and Verifiable Backup Core

**Branch**: `012-regime-reports-and-backup` | **Date**: 2026-12-29 | **Spec**: [spec.md](file:///d:/money-flow/specs/012-regime-reports-and-backup/spec.md)  
**Input**: Feature specification from `/specs/012-regime-reports-and-backup/spec.md`

## Summary

Implement Option 4 + Option 5 in the Rust/Actix/PostgreSQL backend:
1. **Regime-Aware Financial Statements & BCTC XML (`TT133_2016` vs `TT99_2025`)**: Parameterize `BalanceSheetDto`, `IncomeStatementDto`, and `build_bctc_xml` by `company_profile.regime_code` (`B01a-DNN` / `B02-DNN` / `BCTC_TT133` vs `B 01-DN` / `B 02-DN` / `BCTC_TT99`).
2. **Annual CIT (`03/TNDN`) & PIT (`05/QTT-TNCN`) HTKK XML**: Add `src/reporting/tax_finalization.rs` exposing `GET /api/v1/reports/htkk/cit-03tndn` and `GET /api/v1/reports/htkk/pit-05qtt`.
3. **Verifiable Client Backup & Safe Restore**: Add `src/ops/backup.rs` exposing `POST /api/v1/ops/backup`, `POST /api/v1/ops/backup/verify`, and `POST /api/v1/ops/backup/restore` with SHA-256 manifest verification, MST guard, empty-target guard, and `BACKUP`/`RESTORE` `audit_logs`.

## Technical Context

**Language/Version**: Rust (2024 edition)  
**Primary Dependencies**: Actix Web 4, SQLx 0.8 (`PgPool`), `rust_decimal::Decimal`, `quick-xml`, `sha2`, `serde`, `serde_json`, `chrono`  
**Storage**: PostgreSQL 16+ (no new migrations required; uses existing client tables)  
**Testing**: `cargo test` (`--lib` unit tests) + live PostgreSQL `#[ignore]` integration test (`tests/regime_reports_and_backup_integration.rs`)  
**Constraints**: Zero-float (`Decimal`), RBAC (`require_admin` on backup/restore), non-destructive `audit_logs`, `cargo clippy --all-targets -- -D warnings`.

## Constitution Check

- **I. Financial Safety & Zero-Float Guarantee**: PASS — All report/tax calculations use `Decimal`; `BCTC` XML rejects unbalanced Balance Sheets; restore blocks non-empty ledgers.
- **II. Two-Plane Tenant Isolation & Server-Derived Identity**: PASS — Client resolved via `ActiveClient::resolve`; backup/restore requires `ADMIN` and enforces `manifest.company_id == client.company_id`.
- **III. Unified Modular Monolith & Explicit Ownership**: PASS — Tax finalization in `src/reporting/tax_finalization.rs`; backup/restore in `src/ops/backup.rs`.
- **IV. Backend-First, Contract-Driven & Test-First Delivery**: PASS — `docs/api/openapi.yaml`, unit tests, and live PG contract tests included; frontend out of scope per A-004.
- **V. Vietnamese Statutory Fidelity & Non-Destructive Auditability**: PASS — `TT133_2016` (`B01a-DNN`, `B02-DNN`, `BCTC_TT133`), `TT99_2025` (`B 01-DN`, `B 02-DN`, `BCTC_TT99`), `03/TNDN`, `05/QTT-TNCN`, and atomic `audit_logs`.

## Project Structure

```text
src/
├── reporting/
│   ├── b01_dn.rs            # Add regime_code & form_code to BalanceSheetDto
│   ├── mod.rs               # Add regime_code & form_code to IncomeStatementDto; pub mod tax_finalization
│   ├── htkk_xml.rs          # Regime-aware build_bctc_xml + export_htkk_bctc
│   └── tax_finalization.rs  # GET /api/v1/reports/htkk/cit-03tndn & pit-05qtt + XML builders
├── ops/
│   ├── mod.rs               # pub mod backup
│   └── backup.rs            # POST /api/v1/ops/backup, /verify, /restore
└── lib.rs                   # Register new routes

docs/api/openapi.yaml
tests/regime_reports_and_backup_integration.rs
```

## Complexity Tracking

No constitution violations; zero new crates or schema migrations.
