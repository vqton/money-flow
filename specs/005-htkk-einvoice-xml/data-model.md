# Data Model: HTKK XML & E-Invoice XML

No new PostgreSQL tables or columns are introduced. Feature operates over existing Client Accounting Plane tables (`vouchers`, `voucher_lines`, `suppliers`, `customers`, `company_profile`, `audit_logs`).

## In-Memory / API DTOs

### 1. `ParseEInvoiceRequest`
- `mode`: `"INPUT" | "OUTPUT"`
- `xml_content`: `String` (max 5 MiB, UTF-8)

### 2. `ParsedEInvoiceDto`
- `mode`: `"INPUT" | "OUTPUT"`
- `invoice_serial`: `String` (`KHMSHDon` + `KHHDon`)
- `invoice_no`: `String` (`SHDon`)
- `invoice_date`: `NaiveDate` (`NLap`)
- `currency_code`: `String` (default `"VND"`)
- `seller`: `EInvoicePartyDto` (`tax_code`, `name`, `address`)
- `buyer`: `EInvoicePartyDto` (`tax_code`, `name`, `address`)
- `partner_matched`: `bool`
- `matched_partner_id`: `Option<i64>`
- `matched_partner_name`: `Option<String>`
- `duplicate_voucher_id`: `Option<i64>`
- `duplicate_voucher_number`: `Option<String>`
- `lines`: `Vec<EInvoiceLineDto>` (`line_no`, `item_name`, `uom`, `qty: Decimal`, `unit_price: Decimal`, `vat_rate: String`, `net_amount: Decimal`, `vat_amount: Decimal`)
- `total_net`: `Decimal`
- `total_vat`: `Decimal`
- `total_gross`: `Decimal`

### 3. Duplicate Detection Query Invariant
Match `vouchers` where:
- `company_id = $1`
- `partner_tax_code = $2` (seller `MST` for `INPUT`, buyer `MST` for `OUTPUT`)
- `invoice_serial = $3` AND `invoice_no = $4`
- `status = 'POSTED'` AND `COALESCE(correction_type, '') <> 'FULL_REVERSAL'`
(Ensures `REVERSED` original + `FULL_REVERSAL` contra pair do not block re-import.)
