# SPEC-AR-001: Accounts Receivable & Revenue Core (`P4`)

**Status:** `Approved` | **Module:** `AR` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P4` | **BRD:** [06-module-ar.md](../brd/06-module-ar.md)

## 1. Scope (P4 Core)
- **Master Data:** `Customer` (`id`, `company_id`, `tax_code`, `name`, `credit_limit`, `payment_terms_days`, `active`).
- **Sales & Revenue (`NĐ 254/2026 Đ9.2`):**
  - `SalesInvoice` (`AR_INV`): `Draft -> Posted -> Voided` (`131` debit, `511` or `3387` deferred revenue credit, `3331` VAT output credit).
  - **Credit Limit Invariant (`INV-AR-01`):** Posting a `SalesInvoice` when `customer_outstanding + invoice_total > customer.credit_limit` (when `credit_limit > 0`) is rejected unless `ChiefAccountant` approves override (logged in `audit_logs`).
  - **Deferred Revenue (`BR-AR-001`):** Advance collection (`NĐ 254 Đ9.2`) issues invoice & VAT `3331` immediately while crediting `3387` (unearned revenue) for future period recognition.
- **Receipts & Aging:**
  - `ArReceiptAllocation`: allocates posted `CASH`/`BANK` inflow vouchers against posted `SalesInvoice`s; `allocated_amount <= invoice.outstanding_amount`.
  - **AR Aging:** Deterministic aging buckets (`Current`, `1-30`, `31-60`, `61-90`, `90+` days) computed from `due_date` vs `as_of_date` using `rust_decimal::Decimal`.

## 2. RBAC & SoD
- `JuniorAccountant`: create `Draft` `SalesInvoice`. Cannot `Post`, `Void`, or override `credit_limit`.
- `ChiefAccountant` / `Accountant`: `Post` within authority; `ChiefAccountant` required for `credit_limit` override and `Void`.
- `SystemAdmin`, `FirmOwner`, `Auditor`: `Read-only` or denied per `INV-FND-09`.

## 3. API Endpoints
- `POST /api/v1/companies/{id}/ar/customers` & `GET /api/v1/companies/{id}/ar/customers`
- `POST /api/v1/companies/{id}/ar/invoices` (create draft), `POST /api/v1/companies/{id}/ar/invoices/{inv_id}/post`, `POST /api/v1/companies/{id}/ar/invoices/{inv_id}/void`
- `GET /api/v1/companies/{id}/ar/aging?as_of=YYYY-MM-DD`
