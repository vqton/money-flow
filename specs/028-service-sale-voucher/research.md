# Research: Service Sale Voucher (Bán dịch vụ)

**Feature**: `028-service-sale-voucher` | **Date**: 2026-12-30

## Decision 1: Dedicated Endpoint `POST /api/v1/trading/service-sales` in `src/trading/service_sales.rs`
- **Decision**: Add `POST /api/v1/trading/service-sales` inside `src/trading/service_sales.rs` (exported in `src/trading/mod.rs` and registered in `src/lib.rs`).
- **Rationale**: Mirrors `service_purchases.rs` (`027`), reuses `post_voucher_with_einvoice_in_tx`, `einvoice_xml` (`OUTPUT`), and writes `ar_ap_ledger` (`CUSTOMER`, `INCREASE`) when `payment_mode == CREDIT`, with zero `inventory_movements` and zero COGS.
- **Alternatives considered**: Reusing `VoucherFormPage` (`POST /api/v1/accounting/vouchers`) — rejected because it does not write `ar_ap_ledger` `CUSTOMER` open items, breaking AR Aging, AR Receipt allocation, and Period Close reconciliation (`GL 131 != ar_ap_ledger`).

## Decision 2: Collection Mode (`CREDIT` `131*` vs `CASH` `111*` vs `BANK` `112*`) & Output VAT Account (`3331` / `33311`)
- **Decision**: Support `payment_mode`: `"CREDIT"` (debits `131*`, default `"131"`, inserts `ar_ap_ledger` `CUSTOMER` `INCREASE`), `"CASH"` (debits `111*`, default `"1111"`, 0 `ar_ap_ledger` rows), and `"BANK"` (debits `112*`, default `"1121"`, 0 `ar_ap_ledger` rows). Output VAT credits `vat_account_code` (defaults to `"3331"` or `"33311"` depending on caller/COA, backend defaults to `"3331"` if omitted).
- **Rationale**: In `TT99_2025` COA seed, `"3331"` is a leaf (`is_detail = TRUE`), while in `TT133_2016` or customized COAs `"33311"` may be used. Frontend resolves the default VAT account dynamically from `detailAccounts` (preferring `'33311'` -> `'3331'`).

## Decision 3: Frontend Route & 3-Tab UX (`ACC-SAL-004` `/service-sales/new`)
- **Decision**: Add `ACC-SAL-004` (`/service-sales/new`, label `Bán dịch vụ`) under `Bán hàng` in `AppShell.tsx` and `WorkspacePage.tsx`, implementing `ServiceSaleFormPage.tsx` with 3 tabs (`1. Hạch toán doanh thu`, `2. Hóa đơn GTGT & XML HĐĐT`, `3. Diễn giải & Tham chiếu`), `BigInt` banker's-rounding VAT parity, `OPEN`/`CLOSED`/`UNMATCHED` period lock, and `OUTPUT` XML e-invoice import.
