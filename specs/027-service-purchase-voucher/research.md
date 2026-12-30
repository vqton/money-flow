# Research: Service Purchase Voucher (Mua dịch vụ)

**Feature**: `027-service-purchase-voucher` | **Date**: 2026-12-30

## Decision 1: Dedicated Endpoint `POST /api/v1/trading/service-purchases` in `src/trading/`
- **Decision**: Add `POST /api/v1/trading/service-purchases` (and `GET /api/v1/trading/service-purchases` or reuse `accountingApi.listVouchers` / `PURCHASE` filter) inside `src/trading/service_purchases.rs` (wired in `src/trading/mod.rs` and `src/main.rs`).
- **Rationale**:
  - `POST /api/v1/accounting/vouchers` (`VoucherFormPage`) writes GL + `EInvoiceMeta` only and does NOT insert into `ar_ap_ledger`, which breaks `AP Aging`, `open-invoices`, `AP Payment`, and blocks `period_closing` (`GL 331 != ar_ap_ledger`).
  - `POST /api/v1/treasury/cash-out` (`direct_cash_out`) only handles immediate cash/bank payments (`1111`/`1121`), not unpaid `331` accrual.
  - `POST /api/v1/trading/purchases` requires `warehouse_id` and `item_id` and inserts `inventory_movements`.
  - Placing `service_purchases.rs` in `src/trading/` reuses `post_voucher_with_einvoice_in_tx`, `einvoice_xml` (`INPUT`), and sits cleanly alongside `purchases` and `purchase-invoices` with zero inventory side effects.
- **Alternatives considered**:
  - Adding an `ar_ap_subledger` flag to `VoucherFormPage` — rejected because accountants in Vietnamese PROD expect a dedicated "Mua dịch vụ" screen with supplier-first UX, no manual `331`/`1331` line typing, and separate role-friendly navigation.

## Decision 2: Payment Mode Support (`CREDIT_331` vs `CASH_1111` / `BANK_1121`)
- **Decision**: Support `payment_mode`: `"CREDIT"` (credits `331` + inserts `ar_ap_ledger` `SUPPLIER` `INCREASE`), `"CASH"` (credits `cash_account_code`, default `"1111"`, no `ar_ap_ledger` open item), and `"BANK"` (credits `cash_account_code`, default `"1121"`, no `ar_ap_ledger` open item).
- **Rationale**: Matches MISA AMIS and FAST Business "Mua dịch vụ" single-screen UX where the user toggles `Chưa thanh toán` (`331`) vs `Thanh toán ngay` (`1111`/`1121`).
- **Alternatives considered**:
  - Credit-only endpoint — rejected because users would have to jump to `CashBankFormPage` for paid service invoices.

## Decision 3: Multi-Line Service & VAT Construction + Zero-Float Precision
- **Decision**: Accept `lines: Vec<ServicePurchaseLineInput>` where each line has `description`, `debit_account_code` (validated as active `is_detail = true` in `accounts`), `amount` (`Decimal > 0`), `vat_rate` (`0`, `5`, `8`, `10`, or `None`/KCT), and optional `vat_account_code` (default `"1331"`). Backend computes `vat_amount = (amount * rate / 100).round_dp(0)` (or client-provided `vat_amount` validated `>= 0` if adjusted by 1–2 VND per invoice rounding). Backend aggregates GL lines: debit each line's `debit_account_code`, debit `1331` for total VAT (`> 0`), and credit `331` (or `1111`/`1121`) for `grand_total`.
- **Rationale**: Vietnamese VAT invoices often have minor 1-VND rounding differences across lines; allowing exact `Decimal` line amounts and optional `vat_amount` override (while defaulting to standard percentage) avoids `1 VND` mismatch against paper/XML e-invoices.
- **Alternatives considered**:
  - Single-line header-only payload — rejected because one service invoice frequently splits across `6422` + `242` or different VAT rates (`8%` + `10%`).

## Decision 4: Non-Destructive Reversal (`void_voucher`) Compatibility
- **Decision**: Reuse existing `POST /api/v1/accounting/vouchers/{id}/void` (`void_voucher` in `src/accounting_core/vouchers.rs`).
- **Rationale**: Because a Service Purchase creates `0` `inventory_movements` and `0` `project_costs`, `void_voucher` already:
  1. Checks `ensure_open_period` (`CANNOT_VOID_IN_CLOSED_PERIOD`).
  2. Checks `has_active_alloc` (`ACTIVE_ALLOCATION_EXISTS`) so settled `331` bills cannot be voided until their AP payment is voided.
  3. Creates a linked `POSTED` `FULL_REVERSAL` contra voucher and reverses `ar_ap_ledger` entries (`DECREASE` / contra) atomically.
  - Note: If a user posts a service line to `154` without `project_costs`, `void_voucher`'s `classify_unsupported_reversal_account` protects `154` WIP integrity; standard `641`/`642`/`242`/`1331`/`331`/`1111`/`1121` reverse cleanly.

## Decision 5: Frontend Route & 3-Tab UX (`ACC-PUR-004` `/service-purchases/new`)
- **Decision**: Add `ACC-PUR-004` (`/service-purchases/new`, label `Mua dịch vụ`) under `Mua hàng` in `WorkspacePage.tsx` (and `RouteKey` in `navigation.ts` / `permissions.ts`), and implement `ServicePurchaseFormPage.tsx` cloning `PurchaseFormPage.tsx`'s 3-tab MISA AMIS / FAST Business structure without warehouse/item fields:
  - Tab 1: `Hạch toán dịch vụ` (service lines grid with Description, Debit Account `642`/`641`/`242`/`154`..., Pre-tax Amount, VAT Rate `0/5/8/10/KCT`, VAT Amount, Total).
  - Tab 2: `Hóa đơn GTGT & XML HĐĐT` (Import XML via `tradingApi.parseEInvoice('INPUT', xml)` + Serial, Invoice No, Invoice Date, Seller Tax Code).
  - Tab 3: `Diễn giải & Tham chiếu` (Voucher description, due date, payment mode details, idempotency key info).
- **Rationale**: Maximizes UI consistency and speed (`MIN INVEST, MAX INCOME`) while keeping `PurchaseFormPage.tsx` focused on inventory purchases.
