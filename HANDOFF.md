# Session Handoff — `money-flow`

**Date:** 2026-12-30  
**Branch:** `main` (`origin/main` synced)

## Completed in This Session
1. **`034-uom-currency-tax-setup` (Đơn vị tính, Loại tiền & Tỷ giá, Biểu thuế & Chính sách Thuế):**
   - **Backend (`src/treasury/master_data/` + `src/lib.rs`):**
     - Split `src/treasury/master_data.rs` into `src/treasury/master_data/{mod.rs,uoms.rs}` (<500 lines/file).
     - Added `PatchUomRequest`, `validate_patch_uom` (with unit tests), and `PATCH /api/v1/accounting/uoms/{id}` with atomic `audit_logs` (`UPDATE_UOM`).
     - Reused existing `exchange_rates` schema (`migrations/client/0015_master_data_and_einvoice.sql` with `rate_date`) and `GET/POST /api/v1/accounting/exchange-rates` (`src/accounting_core/fx.rs`, `201 Created` on upsert).
   - **Frontend (`frontend/src/`):**
     - `api/client.ts`: Added `UomDto`, `ExchangeRateDto`, `UpsertExchangeRateRequest`, and `mdmApi.{createUom,updateUom,listExchangeRates,upsertExchangeRate}`.
     - `pages/mdm/UomTab.tsx` + `WarehousesPage.tsx` + `WorkspacePage.tsx`: Added `Đơn vị tính (ĐVT)` tab (search, Create/Edit modal with `destroyOnHidden`, per-row `Ngừng sử dụng` / `Kích hoạt lại` toggle, `key={activeClient?.company_id ?? 'none'}` on `<WarehousesPage>`).
     - `pages/setup/CurrenciesTab.tsx`, `TaxReferenceTab.tsx`, `CompanySetupPage.tsx`: Upgraded Company Setup to 3 tabs (`Thông tin & Chế độ`, `Loại tiền & Tỷ giá` with `BigInt` rate validation, and read-only `Biểu thuế GTGT & TNCN` statutory reference).
     - `pages/firm/FirmSettingsPage.tsx`: Added `as_of` date filter (local `en-CA`), 3 active summary cards (`VAT_REDUCED_RATE`, `PIT_PERSONAL_DEDUCTION`, `CIT_STANDARD_RATE`), status tags (`Đang hiệu lực`, `Sắp áp dụng`, `Hết hiệu lực`), and `destroyOnHidden` modals.

## Verified Gates
- **Rust:** `cargo fmt --all --check` (pass), `cargo clippy --all-targets -- -D warnings` (0 warnings), `cargo test` (`102/102` unit tests pass), `cargo test --test master_setup_integration -- --ignored --nocapture` (`1/1` pass: `401`, UOM `POST`/`PATCH`/`422`/`404` + `audit_logs`, FX rate `422` & `201` upsert).
- **Frontend:** `cd frontend && npm test` (`43/43` files, `147/147` tests pass), `npm run build` (`tsc -b && vite build` pass).
- **Live Browser E2E:** Verified `/mdm/warehouses` (`Đơn vị tính (ĐVT)` create/edit/deactivate/reactivate) and `/setup/company` (`Loại tiền & Tỷ giá` + `Biểu thuế GTGT & TNCN`) with zero API errors; `/firm/settings` gated behind `ADMIN` role as expected (verified by Vitest + `FirmSettingsPage.test.tsx`, live browser session was `CHIEF_ACCOUNTANT`).
- **Code Review & Index:** `/requesting-code-review` completed (0 Critical; all 3 Important + 3 Minor findings fixed and re-verified); `codegraph sync` up to date; zero orphan processes.

## Next Steps
1. Optional live browser check of `/firm/settings` when signed in as `ADMIN`.
2. Start app anytime from repo root via `.\start.ps1 -Open` (or double-click `start.bat`).
