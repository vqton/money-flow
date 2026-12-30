# Quickstart Validation: Service Purchase Voucher (Mua dịch vụ)

**Feature**: `027-service-purchase-voucher` | **Date**: 2026-12-30

## 1. Backend Verification
```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```
- Contract tests in `tests/http_smoke.rs` (or module tests) verify:
  1. `401` on unauthenticated `POST /api/v1/trading/service-purchases`.
  2. `201 Created` on unpaid `CREDIT` service purchase -> `GL 331` + `ar_ap_ledger` `INCREASE` + `EInvoiceMeta` (`01/GTGT`).
  3. `200 OK` (`replayed: true`) on idempotent retry (including after period close) + `409` on payload mismatch.
  4. `422 PERIOD_CLOSED` on new posting in closed period.
  5. `201 Created` on `CASH` (`1111`) / `BANK` (`1121`) immediate payment -> zero open `ar_ap_ledger` entry.
  6. `void_voucher` (`FULL_REVERSAL`) reverses both GL and `ar_ap_ledger` cleanly, and blocks if active AP settlement exists.

## 2. Frontend Verification
```powershell
cd frontend
npm test
npm run build
```
- `TradingForms.test.tsx` verifies `ServicePurchaseFormPage`:
  - Loading, empty, error Alert, and populated form states.
  - Zero-float `BigInt` scaled line totals (`amount * vat_rate`).
  - Both `CREDIT` (`331`) and `CASH`/`BANK` (`1111`/`1121`) mode rendering and XML HĐĐT import wiring.

## 3. Live Browser E2E Verification
- Navigate to `Nghiệp vụ hàng ngày` -> `Mua hàng` -> `Mua dịch vụ` (`/service-purchases/new`).
- Post an unpaid `CREDIT` service invoice (`6422` + `1331` / `331`) with VAT metadata.
- Verify it appears in `Danh sách Chứng từ` and `Công nợ (131 / 331)` -> `AP Aging`.
