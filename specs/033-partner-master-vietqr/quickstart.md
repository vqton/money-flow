# Quickstart Validation: Customer & Supplier Master Details + VietQR

**Feature**: `033-partner-master-vietqr` | **Date**: 2026-12-30

## 1. Backend Verification

```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --test partner_master_integration -- --ignored --nocapture
```

## 2. Frontend Verification

```powershell
cd d:\money-flow\frontend
npm test
npm run build
```

## 3. Live Browser E2E

1. Open `/partners` (`ACC-MDM-001`).
2. Click `Thêm đối tượng` -> enter Tax Code `0316794479` -> click `Tra cứu MST (VietQR)` -> verify `Tên đối tượng`, `Tên viết tắt`, `Tỉnh / Thành phố`, and `Phường/Xã, Đường, Số nhà` populate.
3. Fill Tab 2 (`Số ngày được nợ: 30`, `Hạn mức nợ: 500000000`) and Tab 3 (`Email nhận HĐĐT`) -> Save.
4. Click `Sửa` on the saved row -> update phone/email -> Save -> verify updated values persist.
