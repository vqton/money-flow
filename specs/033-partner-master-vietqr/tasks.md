---

description: "Task list for Customer & Supplier Master Details + VietQR Tax Code Auto-Fill"
---

# Tasks: Customer & Supplier Master Details + VietQR Tax Code Auto-Fill

**Input**: Design documents from `/specs/033-partner-master-vietqr/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/partner-master-api.md`, `quickstart.md`

**Tests**: Rust unit + PG integration tests (`#[ignore]`) and Vitest unit + DOM behavioral tests are included per Constitution Principle IV.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`)
- Exact file paths included in descriptions

---

## Phase 1: Backend Schema & Partner CRUD/Update (`US1` Backend)

**Purpose**: Extend `customers` & `suppliers` tables, preserve backwards-compatible `POST` / `GET`, and add `PATCH` with `audit_logs`

- [X] T001 Create migration extending `customers` and `suppliers` (`customers.short_name`, `customers.province`, `customers.ward_street`, `customers.payment_term_days`, `customers.credit_limit`, `customers.email` per `data-model.md`) in `migrations/client/0026_partner_details.sql`
- [X] T002 [P] [US1] Write live PG integration test (`401`, `201` extended customer/supplier, `PATCH` update + `audit_logs`, `422` negative `credit_limit` / duplicate code, `404` missing ID) in `tests/partner_master_integration.rs`
- [X] T003 [US1] Extract and extend `PartnerDto`, `CreatePartnerRequest`, `UpdatePartnerRequest`, `create_customer`, `list_customers`, `update_customer`, `create_supplier`, `list_suppliers`, `update_supplier`, and unit tests in `src/treasury/partners.rs`
- [X] T004 [US1] Wire `partners` module in `src/treasury/mod.rs` and register `PATCH` routes in `src/lib.rs`, then run `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`

**Checkpoint**: Backend partner create/list/patch verified and passing Rust + PG tests

---

## Phase 2: VietQR Tax Lookup Helper & Frontend API Client (`US2` + `US1` Contracts)

**Purpose**: Add `vietqr.ts` lookup + 2-level address parser and update `mdmApi` in `client.ts`

- [X] T005 [P] [US2] Implement `lookupVietQrBusiness`, `splitVietnameseAddress`, and MST validation in `frontend/src/api/vietqr.ts`
- [X] T006 [P] [US2] Add unit tests for `splitVietnameseAddress` and `lookupVietQrBusiness` (valid `00` response, invalid MST format, offline/timeout fallback) in `frontend/src/api/vietqr.test.ts`
- [X] T007 [P] [US1] Extend `PartnerDto`, `CreatePartnerRequest`, `UpdatePartnerRequest`, `mdmApi.updateCustomer`, and `mdmApi.updateSupplier` in `frontend/src/api/client.ts`

**Checkpoint**: VietQR lookup helper and `mdmApi` client verified

---

## Phase 3: 3-Tab `PartnerFormDrawer` & Enhanced `PartnersPage` (`US1`, `US2`, `US3`)

**Purpose**: Deliver 3-tab Create/Edit Drawer with VietQR auto-fill and upgraded Partner list with search, `Tỉnh/TP`, `Email HĐĐT`, and `[Sửa]`

- [X] T008 [P] [US1] Write Vitest DOM behavioral tests for `PartnerFormDrawer` (3 tabs, `Tra cứu MST (VietQR)` button, `BigInt` credit limit validation, Create & Edit modes) in `frontend/src/pages/mdm/PartnerFormDrawer.test.tsx`
- [X] T009 [US1] [US2] Create 3-tab `PartnerFormDrawer` (`Thông tin chung` + `[Tra cứu MST (VietQR)]` + 2-level VN address, `Công nợ & Ngân hàng` with `stringMode` `credit_limit`, `Liên hệ & HĐĐT`) in `frontend/src/pages/mdm/PartnerFormDrawer.tsx`
- [X] T010 [P] [US3] Update `PartnersPage.test.tsx` to cover `Tỉnh / Thành phố`, `Email HĐĐT`, search filter, `[Sửa]` button, and error `Alert` in `frontend/src/pages/mdm/PartnersPage.test.tsx`
- [X] T011 [US3] Upgrade `PartnersPage` with search box, `Tỉnh / Thành phố` and `Email HĐĐT` columns, `[Sửa]` row action, and `PartnerFormDrawer` integration in `frontend/src/pages/mdm/PartnersPage.tsx`

**Checkpoint**: Full Create/Edit + VietQR MST Lookup + Searchable Partner List functional

---

## Phase 4: Verification & Sync Gate

- [X] T012 Run backend gate (`cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test` + `cargo test --test partner_master_integration -- --ignored`)
- [X] T013 Run frontend gate (`cd d:\money-flow\frontend && npm test && npm run build`) and live browser verification of `/partners`
- [X] T014 Run `codegraph sync`, mark `tasks.md` `[X]`, and run `/requesting-code-review`
