# Session Handoff — `money-flow`

**Date:** 2026-12-30  
**Base Pushed Commit:** `8d87963` (`origin/main`)  
**Uncommitted Local Changes:** Features `027`, `028`, `029`, `030`, root launcher (`start.ps1`, `start.bat`), and `GEMINI.md` updates (all verified, ready to commit & push).

## Completed in This Session
1. **`027-service-purchase-voucher` (Mua dịch vụ):**
   - Backend: `POST /api/v1/trading/service-purchases` in `src/trading/service_purchases.rs` (`CREDIT` -> `331*` + `ar_ap_ledger` `SUPPLIER` `INCREASE`; `CASH` -> `111*`; `BANK` -> `112*`; `0` `inventory_movements`; `EInvoiceMeta`; `void_voucher` compatible).
   - Frontend: `ServicePurchaseFormPage.tsx` (`/service-purchases/new`, `ACC-PUR-004`) with 3 tabs, `INPUT` XML HĐĐT import, `BigInt` banker's-rounding VAT parity, `OPEN`/`CLOSED`/`UNMATCHED` period lock.
2. **`028-service-sale-voucher` (Bán dịch vụ):**
   - Backend: `POST /api/v1/trading/service-sales` in `src/trading/service_sales.rs` (`CREDIT` -> `131*` + `ar_ap_ledger` `CUSTOMER` `INCREASE`; `CASH` -> `111*`; `BANK` -> `112*`; `0` `inventory_movements`).
   - Frontend: `ServiceSaleFormPage.tsx` (`/service-sales/new`, `ACC-SAL-004`) with 3 tabs, `OUTPUT` XML HĐĐT import, dynamic `5113`/`3331` resolution.
3. **`029-sale-invoice-misa-fast-ux` (Nâng cấp Bán hàng):**
   - Backend: `POST /api/v1/trading/sale-invoices` in `src/trading/sale_invoice.rs` (multi-line goods sale, `CREDIT`/`CASH`/`BANK`, idempotency before `ensure_open_period` & stock lock, ascending `item_id` `FOR UPDATE`, `632/156` COGS).
   - Frontend: Upgraded `SalesFormPage.tsx` to 3-tab multi-line UX with `OUTPUT` XML HĐĐT import and `key={activeClient?.company_id ?? 'none'}`.
4. **`030-inventory-misa-fast-ux` (Nâng cấp Phân hệ Kho):**
   - Backend: `GET /api/v1/trading/inventory-balances` & `POST /api/v1/trading/inventory-vouchers` in `src/trading/inventory_ops.rs` (multi-line `RECEIPT`/`ISSUE`/`TRANSFER`, `idempotency_key` `1..=48`, item-scoped `TRANSFER` `source_ref` `"{idem_key}:{item_id}"` + `split_part` replay).
   - Frontend: Upgraded `InventoryListPage.tsx` (4 KPI cards, filters, 2 tabs: Movement Log + Stock On Hand) and `InventoryFormPage.tsx` (multi-line `RECEIPT`/`ISSUE`/`TRANSFER`, live `Tồn tại kho`, Zero-GL notice).
5. **1-Click Launcher & Rules:**
   - Added root `start.ps1` and `start.bat` (auto-clears stale `accounting.exe`, checks PG `:5432`, starts Actix + Vite).
   - Updated `GEMINI.md` via `/learn` (root launcher, regime-aware default accounts, multi-line `TRANSFER` `source_ref` idempotency, `BigInt` scaled percentage & banker's rounding).

## Verified Gates
- **Rust:** `cargo fmt --all --check` (pass), `cargo clippy --all-targets -- -D warnings` (0 warnings), `cargo test` (`97/97` unit tests pass), live PG integration tests (`service_purchase_credit_cash_idempotency_and_void_roundtrip`, `service_sale_credit_cash_idempotency_and_void_roundtrip`, `sale_invoice_multiline_credit_cash_idempotency_and_stock_guard`, `inventory_balances_and_multiline_voucher_roundtrip`) all passed (`1/1` each).
- **Frontend:** `cd frontend && npm test` (`35/35` files, `124/124` tests pass), `npm run build` (`tsc -b && vite build` pass).
- **Live Browser E2E:** Verified `/service-purchases/new`, `/service-sales/new`, `/sales/new`, `/inventory`, and `/inventory/new` with screenshots and zero runtime page errors.
- **Processes & Index:** Zero orphan `accounting`/dev processes running; `codegraph sync` up to date.

## Next Steps
1. Commit & push local changes (suggested message generated via `/caveman-commit`).
2. Start app anytime from repo root via `.\start.ps1 -Open` (or double-click `start.bat`).
