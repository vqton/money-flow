---
description: "Actionable task list for 005-htkk-einvoice-xml (HTKK XML Export & E-Invoice XML Import)"
---

# Tasks: HTKK XML Export & E-Invoice XML Import

**Input**: Design documents from `/specs/005-htkk-einvoice-xml/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: `US1` (01/GTGT XML), `US2` (Input E-Invoice XML), `US3` (BCTC XML), `US4` (Output E-Invoice XML)

---

## Phase 1: Setup (Shared Infrastructure)

- [x] T001 Add `quick-xml = "0.37"` to `Cargo.toml` and verify `cargo check` resolves cleanly
- [x] T002 [P] Scaffold `src/reporting/htkk_xml.rs` and export `pub mod htkk_xml;` in `src/reporting/mod.rs`
- [x] T003 [P] Scaffold `src/trading/einvoice_xml.rs` and export `pub mod einvoice_xml;` in `src/trading/mod.rs`

---

## Phase 2: Foundational (Shared Helpers)

- [x] T004 Implement shared period-code parser (`YYYY-MM` and `YYYY-QN` -> `(start_date, end_date, tax_period_label)`) and XML element-escaping helpers in `src/reporting/htkk_xml.rs`
- [x] T005 [P] Implement XXE-safe `quick-xml::Reader` helpers (`5 MiB` max payload guard, `Decimal` strict parser, VAT rate token normalizer `"10%"`/`"8%"`/`"5%"`/`"0%"`/`"KCT"`) in `src/trading/einvoice_xml.rs`

**Checkpoint**: Setup & XML foundational helpers ready — user stories can now proceed.

---

## Phase 3: User Story 1 - Export 01/GTGT VAT Declaration XML for HTKK (Priority: P1) 🎯 MVP

**Goal**: Export monthly/quarterly `Tờ khai 01/GTGT` + `Bảng kê 01-1/01-2` HTKK XML from posted (`POSTED`/`REVERSED`) ledger data.
**Independent Test**: `cargo test --lib htkk` verifies `01/GTGT` XML indicators, `MST` header, `REVERSED` net-zero, and zero-filing period; `VatDeclarationPage.test.tsx` verifies enabled download button.

- [x] T006 [US1] Write unit tests in `src/reporting/htkk_xml.rs` for `build_vat_01gtgt_xml` (normal month, quarter `YYYY-QN`, zero-filing, XML escaping)
- [x] T007 [US1] Implement `build_vat_01gtgt_xml` and `GET /api/v1/tax/htkk/vat-01gtgt` (with `ActiveClient::resolve`, `audit_logs` insert `EXPORT_HTKK_VAT`, `application/xml; charset=utf-8` attachment) in `src/reporting/htkk_xml.rs`
- [x] T008 [US1] Register `reporting::htkk_xml::export_htkk_vat_01gtgt` in `src/lib.rs`
- [x] T009 [P] [US1] Add `taxApi.downloadHtkkVatXml(periodCode)` in `frontend/src/api/client.ts` and enable `Xuất XML HTKK` download button in `frontend/src/pages/reporting/VatDeclarationPage.tsx` (update `VatDeclarationPage.test.tsx`)

**Checkpoint**: US1 (`01/GTGT` HTKK XML) functional end-to-end.

---

## Phase 4: User Story 2 - Import Input E-Invoice XML to Pre-Fill Purchase/Expense Vouchers (Priority: P1) 🎯 MVP

**Goal**: Parse TT 78/2021 `<HDon>` XML, match supplier `MST`, detect active duplicate `(partner_tax_code, invoice_serial, invoice_no)`, and pre-fill Purchase form without auto-posting.
**Independent Test**: `cargo test --lib einvoice` verifies `<HDon>` parsing (MISA/VNPT/Viettel variants), `Decimal` accuracy, `422` on malformed/>5 MiB XML, and duplicate exclusion of `REVERSED` vouchers; `TradingForms.test.tsx` verifies upload button.

- [x] T010 [US2] Write unit tests in `src/trading/einvoice_xml.rs` for `parse_hdon_xml` (standard `<HDon>`, missing `<KHMSHDon>`, `"8%"`/`"KCT"` rates, malformed XML `422`, >5 MiB `422`, `Decimal` precision)
- [x] T011 [US2] Implement `parse_hdon_xml` and `POST /api/v1/trading/einvoice/parse` (`INPUT` mode: match `suppliers.tax_code`, check active duplicate in `vouchers` excluding `REVERSED`/`FULL_REVERSAL`) in `src/trading/einvoice_xml.rs`
- [x] T012 [US2] Register `trading::einvoice_xml::parse_einvoice` in `src/lib.rs`
- [x] T013 [P] [US2] Add `tradingApi.parseEInvoiceXml(mode, xmlContent)` in `frontend/src/api/client.ts` and add `Nhập HĐĐT XML` file picker + duplicate/unmatched-supplier `Alert` + form pre-fill in `frontend/src/pages/trading/PurchaseFormPage.tsx` (update `TradingForms.test.tsx`)

**Checkpoint**: US1 + US2 (MVP core) complete and independently testable.

---

## Phase 5: User Story 3 - Export Annual Financial Statements (`BCTC`) XML for HTKK (Priority: P2)

**Goal**: Export `B 01-DN`, `B 02-DN`, `B 03-DN` HTKK `BCTC` XML, blocking unbalanced `B 01-DN` with `422`.
**Independent Test**: `cargo test --lib htkk` verifies `BCTC` XML generation and `422` rejection on unbalanced `B 01-DN`; `FinancialStatementsPage.test.tsx` verifies export button.

- [x] T014 [US3] Write unit tests in `src/reporting/htkk_xml.rs` for `build_bctc_xml` (balanced `B 01-DN` + `B 02-DN` indicators, `422` when `total_assets != total_liabilities + total_equity`)
- [x] T015 [US3] Implement `build_bctc_xml` and `GET /api/v1/reports/htkk/bctc` (with `audit_logs` insert `EXPORT_HTKK_BCTC`) in `src/reporting/htkk_xml.rs` and register in `src/lib.rs`
- [x] T016 [P] [US3] Add `reportingApi.downloadHtkkBctcXml(asOf, periodCode)` in `frontend/src/api/client.ts` and wire `Xuất XML HTKK BCTC` in `frontend/src/pages/reporting/FinancialStatementsPage.tsx` (update `FinancialStatementsPage.test.tsx`)

---

## Phase 6: User Story 4 - Import Output E-Invoice XML for Sales Bookkeeping (Priority: P2)

**Goal**: Reuse `<HDon>` parser in `OUTPUT` mode to match `customers.tax_code` and pre-fill Sales form.
**Independent Test**: `OUTPUT` mode unit/HTTP test matches customer `MST` and flags duplicate sales invoice; `SalesFormPage.tsx` pre-fills customer, serial, invoice no, and lines.

- [x] T017 [US4] Extend `POST /api/v1/trading/einvoice/parse` in `src/trading/einvoice_xml.rs` for `mode = "OUTPUT"` (`customers.tax_code` lookup + sales duplicate check)
- [x] T018 [P] [US4] Add `Nhập HĐĐT XML` pre-fill in `frontend/src/pages/trading/SalesFormPage.tsx` (update `TradingForms.test.tsx`)

---

## Phase 7: Polish & Cross-Cutting Verification

- [ ] T019 Update `docs/api/openapi.yaml` and `frontend/src/api/schema.d.ts` if needed for the 3 new endpoints
- [x] T020 Run full backend gate (`cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`) and frontend gate (`npm test && npm run build`)
- [x] T021 Run `/requesting-code-review` on `005-htkk-einvoice-xml` before sync

---

## Dependencies & Execution Order

- **Phase 1 -> Phase 2 -> US1 / US2 (can run in parallel) -> US3 / US4 -> Phase 7.**
- **MVP Scope:** Complete Phase 1 + Phase 2 + US1 (T006–T009) + US2 (T010–T013) first.
