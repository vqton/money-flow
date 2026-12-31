---

description: "Task list for Fixed Assets Hub Upgrade (035-fa-hub-upgrade)"
---

# Tasks: Fixed Assets Hub Upgrade

**Input**: Design documents from `/specs/035-fa-hub-upgrade/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/fa-hub-api.md`, `quickstart.md`

**Tests**: Rust unit + PG integration tests (`#[ignore]`) and Vitest DOM behavioral tests are included per Constitution Principle IV.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (`US1`, `US2`, `US3`, `US4`)
- Exact file paths included in descriptions

---

## Phase 1: Foundational Schema & Backend Module Split

**Purpose**: Create `asset_depreciation_lines` schema, update backup export/restore table list, and split `src/assets/mod.rs` (<500 lines/file) before implementing story endpoints.

- [X] T001 Create append-only `asset_depreciation_lines` migration (`asset_depreciation_lines.opening_accumulated`, `asset_depreciation_lines.depreciation_amount`, `asset_depreciation_lines.closing_accumulated`, `asset_depreciation_lines.remaining_nbv` per `data-model.md`) with `trg_asset_dep_lines_immutable` in `migrations/client/0027_asset_depreciation_lines.sql`
- [X] T002 Register `asset_depreciation_lines` in client backup export/restore order in `src/ops/backup.rs`
- [X] T003 Split `src/assets/mod.rs` into `src/assets/mod.rs`, `src/assets/fixed_assets.rs`, and `src/assets/depreciation.rs` (keeping `src/assets/disposal.rs`) so all production `.rs` files stay under 500 lines

**Checkpoint**: Schema & modular `src/assets/` foundation compiles (`cargo check`)

---

## Phase 2: User Story 1 & 2 Backend — Opening Accum, Asset Detail (`Thẻ TSCĐ`), and Metadata `PATCH`

**Goal**: Support opening accumulated depreciation (`US2`), `GET /api/v1/assets/fixed-assets/{id}`, and `PATCH /api/v1/assets/fixed-assets/{id}` with disposed guard & `audit_logs` (`US1`).

**Independent Test**: `cargo test` unit tests + `assets_hub_integration` verify `201` create with opening accum, `422` invalid opening accum, `200` detail, `200` patch + `audit_logs`, and `422 ASSET_ALREADY_DISPOSED`.

- [X] T004 [P] [US1] [US2] Write unit tests for `validate_opening_accumulated` (`CreateFixedAssetRequest.opening_accumulated_depreciation` per `data-model.md`) and `validate_patch_fixed_asset` (`PatchFixedAssetRequest.name`, `PatchFixedAssetRequest.expense_account`, `PatchFixedAssetRequest.is_active` per `data-model.md`) in `src/assets/fixed_assets.rs`
- [X] T005 [P] [US1] [US2] [US3] Write live PG integration test (`401`, opening accum `201`/`422`, `GET /fixed-assets/{id}`, `PATCH /fixed-assets/{id}` + `audit_logs`, `depreciate-period` populating `asset_depreciation_lines`, `GET /depreciation-schedule`, and `422` after disposal) in `tests/assets_hub_integration.rs`
- [X] T006 [US2] Extend `CreateFixedAssetRequest` (`CreateFixedAssetRequest.opening_accumulated_depreciation` per `data-model.md`) and `create_fixed_asset` in `src/assets/fixed_assets.rs`
- [X] T007 [US1] Implement `FixedAssetDetailDto`, `PatchFixedAssetRequest`, `get_fixed_asset_detail`, and `update_fixed_asset` (`UPDATE_FIXED_ASSET` `audit_logs` + disposed guard) in `src/assets/fixed_assets.rs`

---

## Phase 3: User Story 3 Backend — Per-Asset Depreciation Schedule

**Goal**: Record per-asset `asset_depreciation_lines` inside `depreciate_period` and expose `GET /api/v1/assets/depreciation-schedule`.

**Independent Test**: Running `POST /api/v1/assets/depreciate-period` inserts matching rows in `asset_depreciation_lines` whose sum equals `asset_depreciation_runs.total_amount`, queryable via `GET /api/v1/assets/depreciation-schedule?period_code=...`.

- [X] T008 [US3] Update `depreciate_period` to insert `asset_depreciation_lines` (`DepreciationScheduleLineDto` fields per `data-model.md`) atomically in `src/assets/depreciation.rs`
- [X] T009 [US3] Implement `DepreciationScheduleLineDto` and `GET /api/v1/assets/depreciation-schedule` in `src/assets/depreciation.rs` and register all new routes in `src/lib.rs`

**Checkpoint**: Backend gate (`cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test` + `cargo test --test assets_hub_integration -- --ignored`) passes

---

## Phase 4: Frontend API Client & Client-Switch Isolation

**Goal**: Add TypeScript DTOs/endpoints and enforce client-switch reset key on `<AssetsPrepaidPage>`.

- [X] T010 [P] Add `opening_accumulated_depreciation`, `PatchFixedAssetRequest`, `DepreciationScheduleLineDto`, `FixedAssetDetailDto`, and `assetsApi.{getFixedAssetDetail,updateFixedAsset,getDepreciationSchedule}` in `frontend/src/api/client.ts`
- [X] T011 [P] Mount `<AssetsPrepaidPage key={activeClient?.company_id ?? 'none'} activePeriod={activePeriod} />` in `frontend/src/pages/WorkspacePage.tsx`

---

## Phase 5: Frontend FA Hub UI (`US1` + `US2` + `US3` + `US4`)

**Goal**: Upgrade `AssetsPrepaidPage.tsx` to a 5-tab MISA AMIS / Fast Business FA Hub with 4-card KPI strip, `Thẻ TSCĐ` drawer, opening accum input, detailed depreciation schedule tab, disposal history tab, and `Sổ TSCĐ (S21-DN)`.

**Independent Test**: Vitest DOM tests assert KPI strip, search/filter, `Thẻ TSCĐ` drawer + metadata edit, opening accum field, depreciation schedule rows, disposal history tab, `S21-DN` register tab, and error `Alert`s.

- [X] T012 [P] [US1] [US2] Create `AssetCardDrawer.tsx` (`Thẻ TSCĐ` profile, depreciation history table, inline edit form with `destroyOnHidden`) in `frontend/src/pages/assets/AssetCardDrawer.tsx`
- [X] T013 [P] [US3] Create `DepreciationScheduleTab.tsx` (period selector, `Chạy khấu hao kỳ` trigger, per-asset schedule table) in `frontend/src/pages/assets/DepreciationScheduleTab.tsx`
- [X] T014 [P] [US4] Create `AssetRegisterS21Tab.tsx` (`Sổ TSCĐ Mẫu S21-DN` fiscal year filter + print layout) in `frontend/src/pages/assets/AssetRegisterS21Tab.tsx`
- [X] T015 [US1] [US2] [US3] [US4] Upgrade `AssetsPrepaidPage.tsx` (4-card `BigInt` KPI strip, search + status filter, `opening_accumulated_depreciation` modal field, 5 tabs: `Danh sách TSCĐ`, `Bảng tính khấu hao`, `Ghi giảm / Thanh lý`, `Sổ TSCĐ (S21-DN)`, `Chi phí trả trước (242)`) in `frontend/src/pages/assets/AssetsPrepaidPage.tsx`
- [X] T016 [P] [US1] [US2] [US3] [US4] Update & expand Vitest DOM behavioral tests for KPI strip, `AssetCardDrawer`, `DepreciationScheduleTab`, `AssetRegisterS21Tab`, and error `Alert`s in `frontend/src/pages/assets/AssetsPrepaidPage.test.tsx`

---

## Phase 6: Verification, Review & Sync Gate

- [X] T017 Run backend gate (`cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test` + `cargo test --test assets_hub_integration -- --ignored --nocapture`)
- [X] T018 Run frontend gate (`cd d:\money-flow\frontend && npm test && npm run build`), live browser verification on `/assets`, `codegraph sync`, mark `tasks.md` `[X]`, and run `/requesting-code-review`

---

## Dependencies & Execution Order

- **Phase 1 (T001–T003)** blocks Phases 2 & 3.
- **Phase 2 (T004–T007)** & **Phase 3 (T008–T009)** complete backend before Phase 5 UI wiring (Phase 4 `T010`–`T011` can run in parallel).
- **Phase 5**: `T012`, `T013`, `T014` are independent files (`[P]`) and feed into `T015` (`AssetsPrepaidPage.tsx`), followed by `T016` tests.
- **MVP Scope**: Phase 1 + Phase 2 + `T010`–`T012` + `T015` (KPI strip + `Thẻ TSCĐ` + Opening Accum).
