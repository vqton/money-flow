# Data Model: Service Sale Voucher (Bán dịch vụ)

**Feature**: `028-service-sale-voucher` | **Date**: 2026-12-30

No new SQL migrations required; reuses `vouchers`, `voucher_lines`, `ar_ap_ledger`, and `audit_logs`.

## Request / Domain Entities

### `ServiceSaleRequest`
| Field | Type | Validation / Rules |
|---|---|---|
| `customer_id` | `i64` | Required; must exist in `customers` (`company_id = active`). |
| `posting_date` | `NaiveDate` | Required (`YYYY-MM-DD`); must fall in an open `accounting_periods` row (unless idempotent replay). |
| `payment_mode` | `ServicePaymentMode` | `"CREDIT"` \| `"CASH"` \| `"BANK"`. Defaults to `"CREDIT"`. |
| `cash_account_code` | `Option<String>` | Used when `CASH` (default `"1111"`, must start with `"111"`) or `BANK` (default `"1121"`, must start with `"112"`). |
| `debit_account_code` | `Option<String>` | Used when `CREDIT` (default `"131"`, must start with `"131"`). |
| `due_date` | `Option<NaiveDate>` | Optional collection due date for credit invoices. |
| `description` | `String` | Required, non-empty trimmed string. |
| `idempotency_key` | `String` | Required, non-empty trimmed unique key per voucher. |
| `lines` | `Vec<ServiceSaleLineInput>` | Required, `len >= 1`. |
| `invoice_serial` | `Option<String>` | Optional VAT e-invoice serial (`Ký hiệu`). |
| `invoice_no` | `Option<String>` | Optional VAT e-invoice number (`Số hóa đơn`). |
| `invoice_date` | `Option<NaiveDate>` | Optional VAT e-invoice date (`YYYY-MM-DD`). |
| `partner_tax_code` | `Option<String>` | Optional customer MST. |

### `ServiceSaleLineInput`
| Field | Type | Validation / Rules |
|---|---|---|
| `description` | `String` | Non-empty line description. |
| `credit_account_code` | `String` | Must exist in `chart_of_accounts` for `company_id` with `is_active = true` and `is_detail = true` (e.g. `5113`, `5111`, `5118`, `711`). |
| `amount` | `Decimal` | Pre-tax revenue (`> 0`). |
| `vat_rate` | `Option<Decimal>` | `None` (KCT) or `0..=100` (`0`, `5`, `8`, `10`). |
| `vat_amount` | `Option<Decimal>` | Optional exact VAT override (`>= 0`); defaults to `(amount * vat_rate / 100).round_dp(0)`. |
| `vat_account_code` | `Option<String>` | Defaults to `"3331"`; validated `is_detail = true` when `vat_amount > 0`. |

## Database Side Effects (Single Transaction)

1. **`vouchers` & `voucher_lines`** (`post_voucher_with_einvoice_in_tx`):
   - Debit line: `"131"` (or `debit_account_code` `131*`) if `CREDIT`, `"111*"` if `CASH`, `"112*"` if `BANK`, `debit = subtotal + vat_total`.
   - Credit lines: one per `credit_account_code` (`credit = amount`).
   - Output VAT credit line (if `vat_total > 0`): `vat_account_code` (`"3331"`/`"33311"`), `credit = vat_total`.
   - `EInvoiceMeta` persisted on `vouchers` for `01/GTGT`.
2. **`ar_ap_ledger`** (ONLY when `payment_mode == "CREDIT"`):
   - `INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction) VALUES ($1, 'CUSTOMER', $2, $3, $4, $5, 'INCREASE')`.
3. **`audit_logs`**:
   - `action = 'SERVICE_SALE'`, `entity_type = 'voucher'`, `entity_id = voucher.id::text`.
