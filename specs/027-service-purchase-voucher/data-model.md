# Data Model: Service Purchase Voucher (Mua dịch vụ)

**Feature**: `027-service-purchase-voucher` | **Date**: 2026-12-30

No new database tables or SQL migrations are required; the feature writes atomically to existing client-plane tables (`vouchers`, `voucher_lines`, `ar_ap_ledger`, `audit_logs`) using `post_voucher_with_einvoice_in_tx`.

## Request / Domain Entities

### `ServicePurchaseRequest`
| Field | Type | Validation / Rules |
|---|---|---|
| `supplier_id` | `i64` | Required; must exist in `partners` (`partner_type = 'SUPPLIER'` or `'BOTH'`, `company_id = active`). |
| `posting_date` | `NaiveDate` | Required (`YYYY-MM-DD`); must fall in an open `accounting_periods` row (unless idempotent replay). |
| `payment_mode` | `ServicePaymentMode` | `"CREDIT"` \| `"CASH"` \| `"BANK"`. Defaults to `"CREDIT"`. |
| `cash_account_code` | `Option<String>` | Required/used when `payment_mode` is `"CASH"` (default `"1111"`) or `"BANK"` (default `"1121"`). Must exist as `is_detail = true` in `accounts`. Ignored/must not override `"331"` when `"CREDIT"`. |
| `credit_account_code` | `Option<String>` | Optional override for `"CREDIT"` mode, defaults to `"331"`; must be `is_detail = true` and `331*`. |
| `due_date` | `Option<NaiveDate>` | Optional payment due date for credit bills. |
| `description` | `String` | Required, non-empty trimmed string. |
| `idempotency_key` | `String` | Required, non-empty trimmed unique key per voucher. |
| `lines` | `Vec<ServicePurchaseLineInput>` | Required, `len >= 1`. |
| `invoice_serial` | `Option<String>` | Optional VAT e-invoice serial (`Ký hiệu`). |
| `invoice_no` | `Option<String>` | Optional VAT e-invoice number (`Số hóa đơn`). |
| `invoice_date` | `Option<NaiveDate>` | Optional VAT e-invoice date (`YYYY-MM-DD`). |
| `partner_tax_code` | `Option<String>` | Optional supplier MST. |

### `ServicePurchaseLineInput`
| Field | Type | Validation / Rules |
|---|---|---|
| `description` | `String` | Line description (non-empty). |
| `debit_account_code` | `String` | Must exist in `accounts` for `company_id` with `is_active = true` and `is_detail = true`. |
| `amount` | `Decimal` | Pre-tax amount (`NUMERIC(18,4)`), strictly `> 0`. |
| `vat_rate` | `Option<Decimal>` | `None` (KCT) or `0`, `5`, `8`, `10`. Reject negative or `> 100`. |
| `vat_amount` | `Option<Decimal>` | Optional exact VAT override (`>= 0`); if `None`, computed as `(amount * vat_rate / 100).round_dp(0)`. |
| `vat_account_code` | `Option<String>` | Defaults to `"1331"`; validated `is_detail = true` when `vat_amount > 0`. |

## Database Side Effects (Single Transaction)

1. **`vouchers` & `voucher_lines`** (via `post_voucher_with_einvoice_in_tx`):
   - Debit lines: one per `ServicePurchaseLineInput` (`debit_account_code`, `debit = amount`).
   - VAT line (if `total_vat > 0`): `vat_account_code` (`"1331"`), `debit = total_vat`.
   - Credit line: `"331"` (if `CREDIT`), `"1111"` (if `CASH`), or `"1121"` (if `BANK`), `credit = subtotal + total_vat`.
   - `EInvoiceMeta` columns (`invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`) persisted on `vouchers` for `01/GTGT` tax reporting.
2. **`ar_ap_ledger`** (ONLY when `payment_mode == "CREDIT"`):
   - `INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction) VALUES ($1, 'SUPPLIER', $2, $3, $4, $5, 'INCREASE')`.
3. **`audit_logs`**:
   - `action = 'SERVICE_PURCHASE'`, `entity_type = 'voucher'`, `entity_id = voucher.id::text`, `details = { supplier_id, payment_mode, subtotal, vat_total, grand_total }`.
