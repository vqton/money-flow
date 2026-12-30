# Data Model: Customer & Supplier Master Details

**Feature**: `033-partner-master-vietqr` | **Date**: 2026-12-30

## Database Tables (`migrations/client/0026_partner_details.sql`)

### `customers` & `suppliers` (Added Columns)
- `short_name`: `VARCHAR(120) NULL`
- `province`: `VARCHAR(120) NULL` (`Tỉnh / Thành phố`)
- `ward_street`: `VARCHAR(255) NULL` (`Phường/Xã, Đường, Số nhà`)
- `partner_group`: `VARCHAR(64) NULL`
- `payment_term_days`: `INTEGER NOT NULL DEFAULT 0 CHECK (payment_term_days >= 0)`
- `credit_limit`: `NUMERIC(18,4) NOT NULL DEFAULT 0.0000 CHECK (credit_limit >= 0)`
- `bank_account`: `VARCHAR(64) NULL`
- `bank_name`: `VARCHAR(120) NULL`
- `bank_branch`: `VARCHAR(120) NULL`
- `contact_name`: `VARCHAR(120) NULL`
- `contact_title`: `VARCHAR(120) NULL`
- `phone`: `VARCHAR(32) NULL`
- `email`: `VARCHAR(120) NULL`
- `notes`: `TEXT NULL`

## DTOs (`src/treasury/partners.rs` & `frontend/src/api/client.ts`)

### `PartnerDto`
- Existing: `id`, `code`, `name`, `tax_code`
- Added: `short_name`, `province`, `ward_street`, `partner_group`, `payment_term_days`, `credit_limit` (`Decimal` / `string`), `bank_account`, `bank_name`, `bank_branch`, `contact_name`, `contact_title`, `phone`, `email`, `notes`

### `VietQrBusinessData` (`frontend/src/api/vietqr.ts`)
- `id`: `string` (Tax Code)
- `name`: `string`
- `internationalName?`: `string`
- `shortName?`: `string`
- `address?`: `string`
