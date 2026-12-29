# Quickstart Validation: `015-financial-position-report`

## Automated Verification
```powershell
cd d:\money-flow\frontend
npm test
npm run build
```

## Live Browser Scenarios (`http://localhost:5173`)
1. Open `Báo cáo Tài chính` (`/reports`) on `0109998888` (`TT99/2025`): verify 5-column `B 01-DN` (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Số cuối năm`, `Số đầu năm`) renders full statutory lines (`100`..`440`).
2. Open `Tham số` modal, toggle `Ẩn chỉ tiêu có số dư = 0`, apply, and verify zero-balance detail rows hide while totals remain.
3. Click a `Thuyết minh` badge (e.g., `V.01`) to switch to `Thuyết minh BCTC (B 09-DN)`; click a non-zero `Số cuối năm` cell to open the drill-down `Drawer`.
4. Switch client to `0106661133` (`TT133/2016`) and verify `B01a-DNN` renders cleanly with reset drawer/parameter state.
