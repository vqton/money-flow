---

description: "Task list for feature 014-ui-wiring-011-012-and-docs"
---

# Tasks: Frontend Wiring for `011`–`012` & Documentation/CI Sync

**Input**: Design documents from `/specs/014-ui-wiring-011-012-and-docs/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/frontend-api-contracts.md`

**Tests**: TDD behavioral Vitest tests (`renderToStaticMarkup`) are included per user story before UI implementation.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: User story label (`US1`, `US2`, `US3`, `US4`, `US5`)

---

## Phase 1: Setup & API Client Contracts

**Purpose**: Extend typed frontend API clients and DTOs for `011`–`012` endpoints before UI story work.

- [x] T001 Add `DisposeAssetPayload` (`disposal_date`, `proceeds_amount`, `vat_rate`, `settlement_method`, `idempotency_key` per `data-model.md#DisposeAssetPayload`), `FixedAssetDisposalDto`, `assetsApi.disposeAsset`, and `assetsApi.listDisposals` in `frontend/src/api/client.ts`
- [x] T002 [P] Extend `CustomerReceiptPayload`, `SupplierPaymentPayload`, `OpenInvoiceDto`, and `TreasurySettlementResult` with `currency_code`, `exchange_rate` (per `data-model.md#CustomerReceiptPayload`), and `realized_fx_gain_loss` in `frontend/src/api/client.ts`
- [x] T003 [P] Add `taxApi.downloadHtkkCit03TndnXml` and `taxApi.downloadHtkkPit05QttXml` in `frontend/src/api/client.ts`
- [x] T004 [P] Add `BackupManifestDto`, `ClientBackupBundleDto`, `BackupVerifyResultDto`, `BackupRestoreResultDto`, and `opsApi.exportBackup` / `opsApi.verifyBackup` / `opsApi.restoreBackup` in `frontend/src/api/client.ts`

**Checkpoint**: All typed API client methods and DTOs compile cleanly (`npm run build` / `tsc -b`).

---

## Phase 2: User Story 1 - Fixed Asset Disposal & Liquidation Workflow (Priority: P1) 🎯 MVP

**Goal**: Allow accountants to dispose/liquidate an active fixed asset from `AssetsPrepaidPage` and inspect disposal history with closed-period and decimal-string guards.

**Independent Test**: Render/exercise `AssetsPrepaidPage` with active/disposed assets and disposal records; verify disposal button disabled on `DISPOSED` assets, disposal modal validates `proceeds_amount` & closed-period `disposal_date`, and disposal history displays linked voucher & NBV.

### Tests for User Story 1 (TDD)

- [x] T005 [US1] Write failing Vitest DOM behavioral tests in `frontend/src/pages/assets/AssetsPrepaidPage.test.tsx` covering loading, active/disposed asset states, disposal history rendering, and error `Alert` state

### Implementation for User Story 1

- [x] T006 [US1] Add `useQuery(['assets', 'disposals'])`, disposal history tab/table with precomputed `_rowKey`, and `Thanh lý` modal (`DisposeAssetPayload.disposal_date`, `DisposeAssetPayload.proceeds_amount` validated via `DECIMAL_RE` / `BigInt`, `vat_rate`, `settlement_method`, preserved `idempotency_key`) in `frontend/src/pages/assets/AssetsPrepaidPage.tsx`
- [x] T007 [US1] Add date-aware closed-period lock check on `DisposeAssetPayload.disposal_date` and disable disposal action for `DISPOSED` assets in `frontend/src/pages/assets/AssetsPrepaidPage.tsx`

**Checkpoint**: User Story 1 passes `npm test` for `AssetsPrepaidPage.test.tsx`.

---

## Phase 3: User Story 2 - Multi-Currency AR/AP Settlement & Realized FX Workflow (Priority: P2)

**Goal**: Support foreign-currency (`currency_code`, `exchange_rate`) customer receipts and supplier payments with currency-matched open-invoice filtering in `CashBankFormPage`.

**Independent Test**: Render/exercise `CashBankFormPage` in `USD` mode; verify open invoices filter by selected currency, non-VND requires positive decimal `exchange_rate`, and query failures show an `Alert` without silent fallback.

### Tests for User Story 2 (TDD)

- [x] T008 [US2] Write failing Vitest DOM behavioral tests in `frontend/src/pages/cash/CashBankFormPage.test.tsx` covering currency selector, `exchange_rate` field visibility/validation, currency-matched open invoices, and master-data error `Alert`

### Implementation for User Story 2

- [x] T009 [US2] Add `currency_code` selector (`VND`, `USD`, `EUR`, `JPY`), positive decimal `exchange_rate` input (`CustomerReceiptPayload.exchange_rate` validated via `BigInt`), and currency-matched `OpenInvoiceDto` filtering in `frontend/src/pages/cash/CashBankFormPage.tsx`
- [x] T010 [US2] Surface `realized_fx_gain_loss` feedback on `TreasurySettlementResult` and rotate `idempotency_key` only on `onSuccess` or mode toggle in `frontend/src/pages/cash/CashBankFormPage.tsx`

**Checkpoint**: User Story 2 passes `npm test` for `CashBankFormPage.test.tsx`.

---

## Phase 4: User Story 3 - Regime-Aware Statutory Reports & Annual Tax Finalization XML (Priority: P3)

**Goal**: Display regime-specific form identifiers (`B01a-DNN`/`B02-DNN` vs `B 01-DN`/`B 02-DN`) in `FinancialStatementsPage` and expose annual `03/TNDN` & `05/QTT-TNCN` HTKK XML downloads in `VatDeclarationPage`.

**Independent Test**: Render `FinancialStatementsPage` with `TT133_2016` vs `TT99_2025` responses and `VatDeclarationPage` with annual tax year export controls; verify form labels and export controls render without errors.

### Tests for User Story 3 (TDD)

- [x] T011 [P] [US3] Add Vitest DOM assertions for `TT133_2016` (`B01a-DNN` / `B02-DNN`) vs `TT99_2025` (`B 01-DN` / `B 02-DN`) form labels in `frontend/src/pages/reporting/FinancialStatementsPage.test.tsx`
- [x] T012 [P] [US3] Add Vitest DOM assertions for `03/TNDN` and `05/QTT-TNCN` tax-year XML export controls and error `Alert` in `frontend/src/pages/reporting/VatDeclarationPage.test.tsx`

### Implementation for User Story 3

- [x] T013 [P] [US3] Update `FinancialStatementsPage` tab/card titles and regime badge to reflect `BalanceSheetDto.regime_code` / `form_code` (`B01a-DNN`/`B02-DNN` for `TT133_2016`, `B 01-DN`/`B 02-DN` for `TT99_2025`) in `frontend/src/pages/reporting/FinancialStatementsPage.tsx`
- [x] T014 [P] [US3] Add tax-year input and `Xuất XML 03/TNDN` + `Xuất XML 05/QTT-TNCN` download actions with loading/error `Alert` feedback in `frontend/src/pages/reporting/VatDeclarationPage.tsx`

**Checkpoint**: User Story 3 passes `npm test` for `FinancialStatementsPage.test.tsx` and `VatDeclarationPage.test.tsx`.

---

## Phase 5: User Story 4 - Administrator Client Backup, Verification & Restore Workspace (Priority: P4)

**Goal**: Replace the static stub in `DbHealthPage` with real `is_system_admin`-gated client backup export, SHA-256 verification, and guarded restore.

**Independent Test**: Render `DbHealthPage` for `isSystemAdmin={false}` (access denied / hidden controls) and `isSystemAdmin={true}` (export, verify, and restore controls); verify SHA-256 manifest display and confirmation guard.

### Tests for User Story 4 (TDD)

- [x] T015 [US4] Create Vitest DOM behavioral tests in `frontend/src/pages/firm/DbHealthPage.test.tsx` covering non-admin restriction, admin backup export manifest rendering, SHA-256 verification result, and restore confirmation guard

### Implementation for User Story 4

- [x] T016 [US4] Pass `isSystemAdmin={me.is_system_admin}` from `WorkspacePage` to `<DbHealthPage />` in `frontend/src/pages/WorkspacePage.tsx`
- [x] T017 [US4] Replace static `accounting_control` sample row in `frontend/src/pages/firm/DbHealthPage.tsx` with `opsApi.exportBackup()`, JSON file upload + `opsApi.verifyBackup(bundle)` (`BackupManifestDto.sha256_checksum`), and guarded `opsApi.restoreBackup(bundle)` gated by `isSystemAdmin`

**Checkpoint**: User Story 4 passes `npm test` for `DbHealthPage.test.tsx`.

---

## Phase 6: User Story 5 - Project Documentation Sync & CI Verification (Priority: P5)

**Goal**: Synchronize `README.md` with delivered `011`–`014` features and verify full local + remote CI quality gates.

- [x] T018 [US5] Update `README.md` to document `011`–`014` capabilities (subledger void & reversal, asset disposal, multi-currency FX settlements, `TT133`/`TT99` reports, `03/TNDN` & `05/QTT-TNCN` HTKK XML, admin client backup/verify/restore, and regime header sync) and verified commands
- [x] T019 [US5] Run full frontend & backend verification gates (`npm test`, `npm run build` in `frontend/`, `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` in root) and inspect remote GitHub Actions CI status (`gh run list -L 3`)

---

## Dependencies & Execution Order

- **Phase 1 (Setup / API Client)**: T001–T004 block UI implementation tasks (T002, T003, T004 can run in parallel).
- **Phase 2–5 (User Stories 1–4)**: Independent of each other once Phase 1 completes; within each story, write tests (Red) before UI edits (Green).
- **Phase 6 (Docs & Verification)**: Runs after US1–US4 complete.

## Implementation Strategy

1. Complete Phase 1 (`frontend/src/api/client.ts`) cleanly.
2. Execute US1 → US2 → US3 → US4 sequentially in TDD (`Red -> Green -> Refactor`).
3. Finish with US5 (`README.md` sync + full Vitest/Vite/Cargo verification + CI check).
