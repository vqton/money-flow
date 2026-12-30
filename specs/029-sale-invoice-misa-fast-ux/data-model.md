# Data Model: Multi-Line Sales Invoice (`sale-invoices`)

**Feature**: `029-sale-invoice-misa-fast-ux` | **Date**: 2026-12-30

No new SQL migrations required; reuses `vouchers`, `voucher_lines`, `inventory_balances`, `inventory_movements`, `ar_ap_ledger`, and `audit_logs`.

## Request / Domain Entities

### `SaleInvoiceRequest`
| Field | Type | Validation / Rules |
|---|---|---|
| `customer_id` | `i64` | Required; must exist in `customers` (`company_id = active`). |
| `warehouse_id` | `i64` | Required; must exist in `warehouses` (`company_id = active`). |
| `posting_date` | `NaiveDate` | Required (`YYYY-MM-DD`); must be in an open period (unless idempotent replay). |
| `payment_mode` | `ServicePaymentMode` | `"CREDIT"` \| `"CASH"` \| `"BANK"`. Defaults to `"CREDIT"`. |
| `cash_account_code` | `Option<String>` | `CASH` -> `"111*"` (default `"1111"`); `BANK` -> `"112*"` (default `"1121"`). |
| `debit_account_code` | `Option<String>` | `CREDIT` -> `"131*"` (default `"131"`). |
| `due_date` | `Option<NaiveDate>` | Optional due date for `CREDIT` sales. |
| `description` | `String` | Non-empty trimmed string. |
| `idempotency_key` | `String` | Non-empty trimmed string. |
| `lines` | `Vec<SaleInvoiceLineInput>` | `len >= 1`. |
| `invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code` | `Option<...>` | Optional `01/GTGT` e-invoice metadata. |

### `SaleInvoiceLineInput`
| Field | Type | Validation / Rules |
|---|---|---|
| `item_id` | `i64` | Must exist in `items` (`company_id = active`). |
| `qty` | `Decimal` | Strictly `> 0`. |
| `unit_price` | `Decimal` | `>= 0`. |
| `revenue_account_code` | `Option<String>` | Defaults to `"5111"`; validated `is_detail = true` in `chart_of_accounts`. |
| `vat_rate` | `Option<Decimal>` | `None` (KCT) or `0..=100`. |
| `vat_amount` | `Option<Decimal>` | Optional exact VAT override (`>= 0`). |
| `vat_account_code` | `Option<String>` | Defaults to `"3331"`. |

## Database Side Effects (Single Transaction)
1. `inventory_balances` updated (`qty_on_hand`, `total_value`) per `item_id` (aggregated if same `item_id` appears on multiple lines).
2. `inventory_movements` inserted with `movement_type = 'ISSUE'` per line.
3. `vouchers` & `voucher_lines`: `Dr 131/1111/1121` (`grand_total`), `Cr 5111/...` (`subtotal`), `Cr 3331` (`vat_total`), plus `Dr 632 / Cr gl_inventory_account` (`total_cogs` when `> 0`).
4. `ar_ap_ledger`: `('CUSTOMER', customer_id, voucher.id, posting_date, grand_total, 'INCREASE')` ONLY when `payment_mode == CREDIT`.
5. `audit_logs`: `action = 'TRADING_SALE_INVOICE'`.
