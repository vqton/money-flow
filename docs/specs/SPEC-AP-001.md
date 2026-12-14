# SPEC-AP-001: Accounts Payable & Purchasing Core (`P4`)

**Status:** `Approved` | **Module:** `AP` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P4` | **BRD:** [05-module-ap.md](../brd/05-module-ap.md)

## 1. Scope (P4 Core)
- **Master Data:** `Supplier` (`id`, `company_id`, `tax_code`, `name`, `is_foreign`, `is_related_party`, `active`).
- **Purchasing & 3-Way Match:**
  - `PurchaseOrder` (`PO`): `Draft -> Approved -> Closed`.
  - `GoodsReceipt` (`GR`): `Draft -> Posted` (references `PO`).
  - `VendorBill` (`AP_BILL`): `Draft -> Matched -> Posted -> Voided` (references `PO` + `GR`, `331` credit, `133` debit when `vat_deductible_flag = true`).
  - **3-Way Match Invariant (`INV-AP-01`):** `VendorBill` quantity and unit price must match `PO` and `GR` within zero tolerance unless `ChiefAccountant` approves an explicit exception (logged in `audit_logs`).
- **Payments & Non-Cash Rule (`INV-AP-02`):**
  - `ApPaymentAllocation`: allocates posted `CASH`/`BANK` outflow vouchers (`>= 5M VND` non-cash rule enforced by `CASH` module) against posted `VendorBill`s; `allocated_amount <= bill.outstanding_amount`.
- **AP Aging:** Deterministic aging buckets (`Current`, `1-30`, `31-60`, `61-90`, `90+` days) computed from `due_date` vs `as_of_date` using `rust_decimal::Decimal`.

## 2. RBAC & SoD
- `JuniorAccountant`: create `Draft` PO, GR, VendorBill. Cannot `Post`, `Void`, or approve 3-way match exceptions.
- `ChiefAccountant` / `Accountant`: `Post` within authority; `ChiefAccountant` required for 3-way match exception approval and `Void`.
- `SystemAdmin`, `FirmOwner`, `Auditor`: `Read-only` or denied per `INV-FND-09`.

## 3. API Endpoints
- `POST /api/v1/companies/{id}/ap/suppliers` & `GET /api/v1/companies/{id}/ap/suppliers`
- `POST /api/v1/companies/{id}/ap/bills` (create draft), `POST /api/v1/companies/{id}/ap/bills/{bill_id}/post`, `POST /api/v1/companies/{id}/ap/bills/{bill_id}/void`
- `GET /api/v1/companies/{id}/ap/aging?as_of=YYYY-MM-DD`
