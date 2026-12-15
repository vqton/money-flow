# Session Handoff — `money-flow`

## 1. Current State (`main` @ `ccf1088`)
- **Backend (Rust 2024 workspace):**
  - `crates/store-sqlite`: Per-client SQLite (`WAL`, `synchronous=FULL`, `BEGIN IMMEDIATE`) + `registry.db`. Client migrations (`0001`–`0020`) are auto-discovered at compile time via `include_dir` in `crates/store-sqlite/src/migrate.rs`.
  - `crates/api` & `apps/server`:
    - **Master Data (`/api/v1/master-data/{kind}`):** Supports `coa`, `partners` (`CUSTOMER`/`VENDOR`/`EMPLOYEE`), `items`, `bank_accounts`, `assets`, and `currencies`, plus `PATCH /{kind}/{code}` for soft-deactivation (`is_active`).
    - **GL Vouchers (`/api/v1/companies/{id}/vouchers`):** Added `GET` list endpoint alongside `POST` draft, `POST .../post`, and `POST .../void`.
    - **Admin (`/api/v1/admin/*`):** Added `GET /api/v1/admin/users` and `GET /api/v1/admin/companies` (`SystemAdmin` only).
    - **Settings (`/api/v1/companies/{id}/settings`):** Extended `company_settings` (`0019`) with `company_name`, `director_name`, `chief_accountant_name`, and `allow_negative_inventory`.
- **Frontend (`frontend/`, Svelte 5 + Tailwind v4):**
  - `MasterDataView.svelte`: 9-card **Danh mục Hub** (1. Khách hàng, 2. Nhà cung cấp, 3. Nhân viên, 4. Vật tư hàng hóa, 5. Hệ thống TK, 6. TK Ngân hàng, 7. Tài sản & Chi phí, 8. Loại tiền FX, 9. Biểu thuế). Fixed `DataGrid.svelte` `col.align` reference bug and disabled dev-mode SW caching in `vite.config.ts`.
  - `GlView.svelte`: Extracted **Chứng từ chung** with List + Entry views, `coa`/`partners` autocomplete, and real-time double-entry equilibrium check.
  - `AdminView.svelte`: Refactored into 4 SOLID sub-components under `frontend/src/views/admin/` (`CompanyAdmin`, `UserRbacAdmin`, `PeriodControl`, `AuditLogView`).
  - `SetupView.svelte`: 3-card statutory settings view.
  - **Testing:** Integrated `vitest` + `@testing-library/svelte` + `jsdom` (`frontend/vitest.config.ts`).

## 2. Verified Gates
- `cargo fmt --check`: **0 diffs**
- `cargo clippy --workspace --all-targets -- -D warnings`: **0 warnings**
- `cargo test -p store-sqlite -p api`: **all passed**
- `frontend/`: `npm test` (**3 files, 7/7 tests passed**), `npm run check` (`tsc --noEmit` **0 errors**), `npm run build` (**exited 0**).

## 3. Next Steps
1. Restart `cargo run -p server` when testing locally so `0020_currencies.sql` and latest routes are active.
2. Add Vitest specs for `GlView.svelte`, `SetupView.svelte`, and `AdminView.svelte`.
3. Add Excel/CSV bulk import (`POST /api/v1/master-data/{kind}/import`) for onboarding.
