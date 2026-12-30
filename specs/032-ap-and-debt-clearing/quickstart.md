# Quickstart Validation: AP Hub (331) & Standalone Debt Clearing (`Cấn trừ công nợ`)

**Feature**: `032-ap-and-debt-clearing` | **Date**: 2026-12-30

## 1. Backend Verification

```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Live PostgreSQL integration test (requires PG `:5432`):
```powershell
cargo test --test treasury_clearing_integration -- --ignored --nocapture
```
Asserts:
- `401` on unauthenticated `GET /unapplied-credits` and `POST /clear`
- `201 -> 200` idempotent replay + `409` on conflicting `idempotency_key` payload
- `422` on over-clearing / mismatched partner / already-cleared pair
- Supplier advance `100M` + purchase bill `200M` -> `POST /clear` `100M` -> `open_amount == 100M`, `unapplied_credits == 0`, `ap_reconciled == true`

## 2. Frontend Verification

```powershell
cd d:\money-flow\frontend
npm test
npm run build
```

## 3. Live Browser E2E

1. Open `/ar-ap`: verify `Phải trả người bán (331)` 4 KPIs, `Hóa đơn mua chưa trả` tab, `PartnerArApDrawer`, and `[Trả tiền]` -> `CashBankFormPage` (`AP_PAYMENT`).
2. Open `Cấn trừ công nợ` tab: select partner with unapplied advance + open invoice, click `[Tự động cấn trừ FIFO]` -> `[Xác nhận cấn trừ]`, verify open balance decreases cleanly.
