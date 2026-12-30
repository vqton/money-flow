# Quickstart Validation: UOM, Currency & Tax Setup

**Feature**: `034-uom-currency-tax-setup` | **Date**: 2026-12-30

## 1. Backend Verification

```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --test master_setup_integration -- --ignored --nocapture
```

## 2. Frontend Verification

```powershell
cd d:\money-flow\frontend
npm test
npm run build
```

## 3. Live Browser E2E

1. Open `/mdm/warehouses` (`Kho hàng & ĐVT`): switch to `Đơn vị tính (ĐVT)`, create `THUNG` (`Thùng`), rename it, toggle `Ngừng sử dụng` -> `Kích hoạt lại`.
2. Open `/setup/company` (`Thông tin & Chế độ`):
   - Switch to `Loại tiền & Tỷ giá`, add `USD` rate `25450` on `2026-12-30`, verify it appears in the table.
   - Switch to `Biểu thuế GTGT & TNCN`, verify read-only `0%/5%/8%/10%/KCT` (`01/GTGT`) and PIT brackets.
3. Open Firm Plane -> `Cấu hình Hệ thống` -> `Chính sách Thuế & Pháp định`: verify active summary cards, `as_of` date filter, and status tags.
