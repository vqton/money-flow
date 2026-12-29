# Quickstart Validation: `017-cashflow-and-notes-report`

## Automated Verification
```powershell
cd d:\money-flow\frontend
npm test
npm run build
```

## Live Browser Scenarios (`http://localhost:5173`)
1. Open `Báo cáo Tài chính` (`/reports`), click `Lưu chuyển Tiền tệ (B 03-DN — 2026-12)` on `0109998888`: verify reconciliation banner (`70 == 110`), sections `I`/`II`/`III`, bold totals (`20`..`70`), `V.01` jump to Notes, and amount drill-down Drawer.
2. Open `Thuyết minh BCTC (B 09-DN)`: verify `Phần I & II` (company/regime), `V.01` Tiền, `V.04` Hàng tồn kho, `V.08` TSCĐ, `V.17` Thuế, `V.25` Vốn CSH, and `Phần VI` KQHĐKD, plus expand/collapse-all toggle.
3. Switch to `0106661133` (`TT133/2016`) and verify `B03-DNN` and `B09-DNN` tab labels and sections render cleanly.
