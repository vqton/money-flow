---
description: "Actionable task list for 006-mvp-wave3-ops-export-rbac"
---

# Tasks: MVP Wave 3 — Statutory Printouts/Excel, Document Storage & RBAC

**Input**: Design documents from `/specs/006-mvp-wave3-ops-export-rbac/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`

## Phase 1: Setup & Migrations

- [x] T001 Add `rust_xlsxwriter = "0.79"`, `sha2 = "0.10"`, `base64 = "0.22"` to `Cargo.toml` and `document_storage_dir` to `src/config.rs` (raise `JsonConfig` limit to 16 MiB in `src/main.rs`)
- [x] T002 [P] Create `migrations/control/0003_rbac_and_firm_settings.sql` (`provider_users.role` + `firm_settings` singleton)
- [x] T003 [P] Create `migrations/client/0018_document_storage.sql` (`documents.storage_key`, `content_type`, `byte_size`)

## Phase 2: User Story 3 — RBAC & Persistent Firm Settings (Backend-First)

- [x] T004 [US3] Add `ProviderRole` (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`), `is_system_admin`, `require_admin`, `require_chief_or_admin` in `src/firm/auth.rs` + unit tests
- [x] T005 [US3] Enforce `require_chief_or_admin` on `close_period`/`reopen_period` (`src/accounting_core/foundation.rs`), `close_fiscal_year` (`src/accounting_core/closing_entries.rs`), `void_voucher`/`adjust_voucher` (`src/accounting_core/vouchers.rs`), and `require_admin` on `provision_client`/`activate_client` (`src/firm/onboarding.rs`)
- [x] T006 [US3] Create `src/firm/users_settings.rs` (`GET/POST /api/v1/firm/users`, `PATCH /api/v1/firm/users/{id}` with last-admin guard, `GET/PUT /api/v1/firm/settings`) and register in `src/firm/mod.rs` + `src/lib.rs`
- [x] T007 [P] [US3] Update `AuthMe` (`role`, `is_system_admin`), add `firmUsersApi` + `firmSettingsApi` in `frontend/src/api/client.ts`, wire `FirmSettingsPage.tsx` (Settings + User Management tabs) and hide restricted actions for `ACCOUNTANT` in `PeriodClosePage.tsx` / `VoucherDetailPage.tsx`

## Phase 3: User Story 2 — Real Document Binary Upload & Download

- [x] T008 [US2] Add `POST /api/v1/documents/upload` (<= 10 MiB, server SHA-256, `{company_id}/{uuid}` storage key, `audit_logs`) and `GET /api/v1/documents/{id}/download` (`nosniff`, `company_id` guard) in `src/ops/mod.rs` + unit tests; register in `src/lib.rs`
- [x] T009 [P] [US2] Wire real file upload & download in `frontend/src/api/client.ts` and `frontend/src/pages/ops/DocumentRepositoryPage.tsx` (+ Vitest test)

## Phase 4: User Story 1 — Statutory Excel Export & Voucher Printouts

- [x] T010 [US1] Create `src/reporting/excel_export.rs` (`GET /api/v1/reports/excel/{book}` for `nkc`, `general-ledger`, `trial-balance`, `ar-ap`, `inventory-card`, `b01-dn`, `b02-dn`, `b03-dn`) + unit tests; register in `src/reporting/mod.rs` + `src/lib.rs`
- [x] T011 [P] [US1] Create `frontend/src/utils/amountInWords.ts` (`BigInt` Vietnamese amount-in-words) + Vitest tests and `frontend/src/components/PrintableVoucherModal.tsx` (`01-TT`, `02-TT`, `01-VT`, `02-VT`, `Phiếu kế toán`)
- [x] T012 [P] [US1] Wire Excel download buttons in `GeneralLedgerPage.tsx`, `TrialBalancePage.tsx`, `ArApSummaryPage.tsx`, `FinancialStatementsPage.tsx`, `InventoryValuationPage.tsx` and Print button in `VoucherDetailPage.tsx`

## Phase 5: Verification & Review

- [x] T013 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `cd frontend; npm test && npm run build`
- [x] T014 Run `/requesting-code-review`, fix findings, `codegraph sync`, commit & `git sync`
