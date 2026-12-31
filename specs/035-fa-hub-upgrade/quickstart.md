# Quickstart Validation: Fixed Assets Hub Upgrade (`035-fa-hub-upgrade`)

## 1. Backend Verification
```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --test assets_hub_integration -- --ignored --nocapture
```
Expected:
- Unit tests verify `validate_opening_accumulated` and `validate_patch_fixed_asset`.
- `assets_hub_integration` verifies `401` unauthenticated, `201` create with `opening_accumulated_depreciation`, `422` when `opening_accumulated_depreciation > original_cost`, `200` `GET /fixed-assets/{id}`, `200` `PATCH /fixed-assets/{id}` + `audit_logs` (`UPDATE_FIXED_ASSET`), `201` `depreciate-period` populating `asset_depreciation_lines`, `200` `GET /depreciation-schedule?period_code=...`, and `422` `PATCH` after disposal.

## 2. Frontend Verification
```powershell
cd d:\money-flow\frontend
npm test
npm run build
```
Expected: All Vitest specs (`AssetsPrepaidPage.test.tsx`, drawer/tab specs) pass and `vite build` succeeds with zero TypeScript errors.

## 3. Live Browser Walkthrough
1. Open `/assets` (`Tài sản cố định & CCDC`): verify 4 KPI cards (`Tổng Nguyên giá`, `Đã khấu hao lũy kế`, `Giá trị còn lại`, `Đang khấu hao`).
2. Create an asset with `Đã khấu hao lũy kế đầu kỳ > 0`; verify `Giá trị còn lại` matches `Nguyên giá - Đã khấu hao`.
3. Click an asset row to open `Thẻ TSCĐ` Drawer; edit `Tên tài sản` / `TK chi phí` and save.
4. Switch to `Bảng tính khấu hao`, run depreciation for an open period, and verify per-asset rows appear.
5. Switch to `Ghi giảm / Thanh lý` and `Sổ TSCĐ (S21-DN)` tabs and verify table & print view.
