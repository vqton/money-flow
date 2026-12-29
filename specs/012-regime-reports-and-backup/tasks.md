---

description: "Task list for 012-regime-reports-and-backup: Regime-Aware Statutory Reports, Tax Finalization XML, and Verifiable Backup Core"
---

# Tasks: Regime-Aware Statutory Reports, Tax Finalization XML, and Verifiable Backup Core

**Input**: Design documents from `/specs/012-regime-reports-and-backup/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`, `quickstart.md`

**Tests**: Unit tests (`--lib`) and live PostgreSQL HTTP contract tests (`tests/regime_reports_and_backup_integration.rs`) are included per Constitution Principle IV.

**Organization**: Tasks are grouped by user story (`US1`, `US2`, `US3`) to enable independent implementation and verification.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`)
- Include exact file paths in descriptions

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Update OpenAPI contract and module wiring shared across stories.

- [X] T001 Update `docs/api/openapi.yaml` with `/reports/htkk/cit-03tndn`, `/reports/htkk/pit-05qtt`, `/ops/backup`, `/ops/backup/verify`, `/ops/backup/restore`, `BackupManifest`, and `ClientBackupBundle` from `specs/012-regime-reports-and-backup/contracts/openapi-delta.yaml`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Add regime lookup helper in `src/reporting/mod.rs` used by both `US1` financial statements and `US2` tax finalization.

- [X] T002 Add `load_client_regime_code(pool, company_id)` and `form_codes_for_regime(regime_code)` helpers in `src/reporting/mod.rs` returning `("B01a-DNN", "B02-DNN")` for `TT133_2016` and `("B 01-DN", "B 02-DN")` for `TT99_2025`

**Checkpoint**: Regime lookup ready — user stories can now proceed.

---

## Phase 3: User Story 1 - Regime-Aware Financial Statements & HTKK BCTC XML (Priority: P1) 🎯 MVP

**Goal**: Parameterize Balance Sheet (`B 01-DN` / `B01a-DNN`), Income Statement (`B 02-DN` / `B02-DNN`), and HTKK BCTC XML (`BCTC_TT99` / `BCTC_TT133`) by client `regime_code`.

**Independent Test**: Onboard a `TT133_2016` client and a `TT99_2025` client, generate financial statements and BCTC XML, and confirm `TT133_2016` emits `B01a-DNN` / `B02-DNN` / `BCTC_TT133` while `TT99_2025` emits `B 01-DN` / `B 02-DN` / `BCTC_TT99`.

### Tests for User Story 1

- [X] T003 [P] [US1] Add unit tests in `src/reporting/htkk_xml.rs` verifying `build_bctc_xml_for_regime` outputs `<maTKhai>BCTC_TT133</maTKhai>` + `<B01a_DNN>` for `TT133_2016` and preserves `BCTC_TT99` + `<B01_DN>` for `TT99_2025`
- [X] T004 [P] [US1] Add US1 scenarios in `tests/regime_reports_and_backup_integration.rs` verifying `TT133_2016` client returns `form_code: "B01a-DNN"` / `"B02-DNN"` and `<maTKhai>BCTC_TT133</maTKhai>`

### Implementation for User Story 1

- [X] T005 [US1] Add `regime_code` and `form_code` (`data-model.md` `BalanceSheetDto.regime_code`, `BalanceSheetDto.form_code`) to `BalanceSheetDto` and `compute_balance_sheet_for_date` in `src/reporting/b01_dn.rs`
- [X] T006 [US1] Add `regime_code` and `form_code` (`data-model.md` `IncomeStatementDto.regime_code`, `IncomeStatementDto.form_code`) to `IncomeStatementDto` and `income_statement` in `src/reporting/mod.rs`
- [X] T007 [US1] Implement `build_bctc_xml_for_regime` (keeping `build_bctc_xml` wrapper) and update `export_htkk_bctc` in `src/reporting/htkk_xml.rs` to pass `bs.regime_code`

**Checkpoint**: User Story 1 is independently functional and tested.

---

## Phase 4: User Story 2 - Annual CIT (`03/TNDN`) & PIT Finalization (`05/QTT-TNCN`) HTKK XML Export (Priority: P2)

**Goal**: Provide `GET /api/v1/reports/htkk/cit-03tndn?year=YYYY` and `GET /api/v1/reports/htkk/pit-05qtt?year=YYYY` XML exports reconciled to posted `8211`/`3334` and payroll `3335` totals.

**Independent Test**: Post revenue/expense/CIT provision and payroll runs in `2026`, export both `03/TNDN` and `05/QTT-TNCN` XMLs, and verify valid XML structure and exact totals (including loss case = 0 CIT and zero-payroll valid XML).

### Tests for User Story 2

- [X] T008 [P] [US2] Add unit tests in `src/reporting/tax_finalization.rs` for `build_cit_03tndn_xml` (profit + loss clamping to `0`) and `build_pit_05qtt_xml` (active payroll + zero-filing)
- [X] T009 [P] [US2] Add US2 HTTP contract scenarios in `tests/regime_reports_and_backup_integration.rs` covering `401`, `422` invalid year, `03/TNDN` reconciliation, and `05/QTT-TNCN` reconciliation

### Implementation for User Story 2

- [X] T010 [US2] Create `src/reporting/tax_finalization.rs` implementing `Cit03TndnSummary` (`data-model.md` `Cit03TndnSummary.tax_year`, `taxable_income`, `cit_rate`, `cit_payable`), `Pit05QttSummary`, pure XML builders, and `export_htkk_cit_03tndn` + `export_htkk_pit_05qtt` handlers
- [X] T011 [US2] Export `pub mod tax_finalization;` in `src/reporting/mod.rs` and register both routes in `src/lib.rs`

**Checkpoint**: User Stories 1 and 2 both work independently.

---

## Phase 5: User Story 3 - Verifiable Client Backup Snapshot, Checksum Manifest & Safe Restore (Priority: P3)

**Goal**: Provide `ADMIN`-only `POST /api/v1/ops/backup`, `POST /api/v1/ops/backup/verify`, and `POST /api/v1/ops/backup/restore` with SHA-256 manifest verification, MST guard, empty-target guard, and `BACKUP`/`RESTORE` audit logs.

**Independent Test**: Export client backup, verify `valid: true`, mutate 1 field -> `valid: false` and restore rejected (`422`), mismatch MST -> `422`, restore into empty matching-MST client -> `200` with full data & `BACKUP`/`RESTORE` audit entries.

### Tests for User Story 3

- [X] T012 [P] [US3] Add unit tests in `src/ops/backup.rs` verifying SHA-256 manifest computation (`data-model.md` `BackupManifest.sha256_checksum`), bit-exact verification, and tamper detection
- [X] T013 [P] [US3] Add US3 HTTP contract scenarios in `tests/regime_reports_and_backup_integration.rs` covering `403` non-admin rejection, backup export + verify, tampered checksum `422`, MST mismatch `422`, non-empty target `422`, and clean restore `200`

### Implementation for User Story 3

- [X] T014 [US3] Create `src/ops/backup.rs` implementing `BackupManifest` (`data-model.md` `BackupManifest.sha256_checksum`), `ClientBackupBundle`, `compute_bundle_sha256`, `export_client_backup`, `verify_client_backup`, and `restore_client_backup`
- [X] T015 [US3] Export `pub mod backup;` in `src/ops/mod.rs` and register `/api/v1/ops/backup`, `/verify`, `/restore` routes in `src/lib.rs`

**Checkpoint**: All 3 user stories are independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T016 Run sequential Rust verification gate (`cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo test --test regime_reports_and_backup_integration -- --ignored`) and `codegraph sync`
- [X] T017 Run `/requesting-code-review` on `012-regime-reports-and-backup` and resolve any findings before commit

---

## Dependencies & Execution Order

- **Phase 1–2**: `T001`–`T002` first.
- **Phase 3 (US1)**: `T003`–`T007` (depends on `T002`).
- **Phase 4 (US2)**: `T008`–`T011` (depends on `T001`–`T002`; parallelizable with US1/US3).
- **Phase 5 (US3)**: `T012`–`T015` (depends on `T001`; parallelizable with US1/US2).
- **Phase 6**: `T016`–`T017` after Phases 3–5.
