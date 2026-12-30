# API & UI Contracts: Customer & Supplier Master Details + VietQR

**Feature**: `033-partner-master-vietqr` | **Date**: 2026-12-30

## 1. Backend Endpoints (`src/treasury/partners.rs`)

- **`GET /api/v1/treasury/customers`** & **`GET /api/v1/treasury/suppliers`**:
  - Returns `PartnerDto[]` including all 14 extended fields.
- **`POST /api/v1/treasury/customers`** & **`POST /api/v1/treasury/suppliers`**:
  - Accepts `CreatePartnerRequest` (`code`, `name`, optional `tax_code` + optional extended fields).
  - Validates `code` (`1..=32`), `name` non-empty, `payment_term_days >= 0`, `credit_limit >= 0` (`422` on violation, `23505` -> `422` on duplicate `code`).
- **`PATCH /api/v1/treasury/customers/{id}`** & **`PATCH /api/v1/treasury/suppliers/{id}`**:
  - Auth: Authenticated user + `ActiveClient::resolve` (`401` if unauthenticated).
  - Updates partner fields for `WHERE company_id = $1 AND id = $2` (`404` if not found, `422` on invalid/duplicate `code` or negative `payment_term_days` / `credit_limit`).
  - Writes `audit_logs` (`UPDATE_CUSTOMER` / `UPDATE_SUPPLIER`) atomically in the same transaction.

## 2. Frontend VietQR Helper (`frontend/src/api/vietqr.ts`)

- `lookupVietQrBusiness(taxCode: string)`:
  - Validates `^\d{10}(\d{3})?$` (10 or 13 digits).
  - Calls `GET https://api.vietqr.io/v2/business/{taxCode}` with 5s timeout.
  - Checks `json.code === '00' && json.data` and returns `{ taxCode, name, shortName, province, wardStreet }`.
  - Throws descriptive Vietnamese error on invalid format, timeout/offline, or not-found.
