# Quickstart Validation: `016-income-statement-report`

## Automated Verification
```powershell
cd d:\money-flow\frontend
npm test
npm run build
```

## Live Browser Scenarios (`http://localhost:5173`)
1. Open `Báo cáo Tài chính` (`/reports`), switch to `KQ Hoạt động Kinh doanh (B 02-DN — 2026-12)` on `0109998888`.
2. Verify 5-column table (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Kỳ này`, `Kỳ trước`) displays all 16 statutory lines (`01`..`60`).
3. Toggle `Ẩn chỉ tiêu có số dư = 0` in `Tham số` and verify zero-only detail rows hide while profit totals (`10`, `20`, `30`, `40`, `50`, `60`) remain.
4. Click `VI.01` to switch to `Thuyết minh BCTC (B 09-DN)` and click a `Kỳ này` amount to open the drill-down `Drawer`.
