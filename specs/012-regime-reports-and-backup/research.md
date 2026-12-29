# Research: Regime-Aware Statutory Reports, Tax Finalization XML, and Verifiable Backup Core

**Feature**: `012-regime-reports-and-backup`  
**Date**: 2026-12-29

## Decisions & Rationale

### 1. Regime-Aware Financial Statements & BCTC XML (`TT133_2016` vs `TT99_2025`)
- **Decision**: Read `company_profile.regime_code` inside `compute_balance_sheet_for_date`, `income_statement`, and `export_htkk_bctc`, and add `regime_code` and `form_code` (`B01a-DNN` / `B02-DNN` for `TT133_2016`, `B 01-DN` / `B 02-DN` for `TT99_2025`) to report DTOs. In `build_bctc_xml`, switch envelope `<maTKhai>` (`BCTC_TT133` vs `BCTC_TT99`) and inner report tags (`B01a_DNN`/`B02_DNN` vs `B01_DN`/`B02_DN`).
- **Rationale**: Keeps existing `/api/v1/reports/*` routes backward-compatible while ensuring SME clients under Circular 133/2016/TT-BTC emit valid TT133 form codes and XML tags.
- **Alternatives Considered**: Separate `/api/v1/reports/tt133/*` endpoints. Rejected because the active client's regime is already fixed in `company_profile.regime_code`.

### 2. Annual HTKK `03/TNDN` & `05/QTT-TNCN` XML Builders
- **Decision**: Create `src/reporting/tax_finalization.rs` exposing `GET /api/v1/reports/htkk/cit-03tndn?year=YYYY` and `GET /api/v1/reports/htkk/pit-05qtt?year=YYYY`, reusing `write_envelope_header` / `quick_xml::Writer` helpers from `htkk_xml.rs`.
- **Rationale**: Respects the 500-line module size cap (`AGENTS.md` §6) while keeping all HTKK XML escaping and header conventions uniform.
- **Loss & Zero-Filing Handling**: For `03/TNDN`, if `profit_before_tax <= 0`, `taxable_income = 0` and `cit_payable = 0` (never negative tax). For `05/QTT-TNCN`, zero payroll runs produce a valid zero-filing XML envelope.

### 3. Portable Client Backup Snapshot & SHA-256 Restore
- **Decision**: Create `src/ops/backup.rs` with `POST /api/v1/ops/backup`, `POST /api/v1/ops/backup/verify`, and `POST /api/v1/ops/backup/restore` (all `ADMIN`-only via `require_admin`).
- **Rationale**: Using a structured JSON snapshot with canonical serialization and `sha2::Sha256` works natively on both Windows and Linux on-premises deployments without requiring `pg_dump` in `PATH`.
- **Safety Invariants**:
  - `verify` recomputes SHA-256 of canonical `data` JSON and compares to `manifest.sha256_checksum`.
  - `restore` rejects `manifest.company_id != active_client.company_id` (`422 MST_MISMATCH`), rejects checksum mismatch (`422 CHECKSUM_MISMATCH`), and rejects non-empty target ledgers (`SELECT COUNT(*) FROM vouchers > 0` -> `422 TARGET_NOT_EMPTY`) so posted audit trails are never overwritten.
