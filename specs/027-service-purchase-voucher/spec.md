# Feature Specification: Service Purchase Voucher (Mua dịch vụ)

**Feature Branch**: `027-service-purchase-voucher`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: User description: "Create dedicated Service Purchase (Mua dịch vụ) capability for non-inventory vendor bills in Vietnamese SME accounting, supporting credit accrual (331) and immediate cash/bank payment (111/112), expense/prepaid/WIP routing (642/641/242/154), input VAT (1331) and Decree 123 XML e-invoice import, and full AP subledger & period-close reconciliation."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Record Unpaid Service Vendor Bill (Ghi nhận mua dịch vụ chưa thanh toán) (Priority: P1)

An accountant receives a B2B service invoice (e.g., office rent, electricity/water, internet, audit, legal, logistics, SaaS subscription, or subcontracted service) with deferred payment terms. They open the Service Purchase screen, select the Supplier, choose "Credit / Unpaid" (`Chưa thanh toán`), enter the service description, expense/prepaid/project account (such as `642`, `641`, `242`, or `154`), pre-tax amount, and input VAT rate, plus the VAT invoice metadata, and post the voucher.

**Why this priority**: In Vietnamese production environments, over 80% of B2B service invoices are accrued on Accounts Payable (`331`) first and settled days or weeks later via bank transfer. Without a dedicated Service Purchase workflow that posts both General Ledger entries and Accounts Payable subledger open items atomically, unpaid service bills either break AP Aging and Vendor Payment settlement or block monthly Period Closing due to GL-vs-subledger imbalance.

**Independent Test**: Can be fully tested by posting an unpaid service purchase for a supplier, verifying that the General Ledger balances (`Dr Expense/Prepaid + Dr Input VAT == Cr Accounts Payable`), verifying that the bill appears immediately in AP Open Invoices / AP Aging / Supplier Balance, settling it later via an AP Payment voucher, and verifying that Period Close reconciliation passes.

**Acceptance Scenarios**:

1. **Given** an open accounting period and an active supplier, **When** the accountant posts an unpaid service purchase with expense lines (`6422`, `242`) and deductible VAT (`1331`), **Then** the system records a balanced General Ledger voucher (`Cr 331`), creates a corresponding open payable item for that supplier, and displays the bill in AP Aging and Open Invoices for future payment.
2. **Given** an unpaid service purchase with input VAT metadata (invoice number, serial, date, supplier tax code), **When** the accountant views the Input VAT Purchase Register (`01/GTGT`), **Then** the service invoice appears with accurate pre-tax value, VAT rate, and VAT amount.
3. **Given** an unpaid service purchase posted for a supplier, **When** the accountant later creates an AP Payment (`Chi trả nhà cung cấp`) for that supplier, **Then** the service bill is selectable for allocation and its remaining payable balance decreases accordingly.

---

### User Story 2 - Import Decree 123 / TT78 XML E-Invoice for Service Purchase (Priority: P2)

An accountant receives an electronic invoice XML file from a service provider. On the Service Purchase screen, they upload or select the XML file, and the system automatically extracts the supplier tax code (matching an existing supplier or alerting if missing), invoice number, serial, invoice date, service line descriptions, pre-tax amounts, and VAT rates so the accountant only needs to verify or adjust the target expense/prepaid account (`642`/`641`/`242`/`154`) before posting.

**Why this priority**: Manual re-entry of vendor tax codes, invoice serials, and line amounts is error-prone and slow. Reusing the existing e-invoice XML parser eliminates typing mistakes on tax registers and speeds up daily bookkeeping.

**Independent Test**: Can be tested by importing a valid input XML e-invoice on the Service Purchase screen and verifying that header invoice fields, matched supplier, and service/VAT lines populate accurately with zero-float decimal precision.

**Acceptance Scenarios**:

1. **Given** a valid input XML e-invoice whose seller tax code matches an existing supplier, **When** the accountant imports the XML on the Service Purchase screen, **Then** the supplier, invoice number, invoice serial, invoice date, service lines, and VAT rates are pre-filled automatically.
2. **Given** an XML e-invoice whose seller tax code does not exist in the supplier directory, **When** the accountant imports the XML, **Then** the system clearly alerts the user that the supplier is not yet registered while still displaying the extracted seller name and tax code.

---

### User Story 3 - Record Immediately Paid Service Purchase (Mua dịch vụ thanh toán ngay bằng Tiền mặt / Tiền gửi) (Priority: P2)

An accountant records a small or urgent service purchase that is paid immediately at the time of invoice receipt (via Cash `1111` or Bank Transfer `1121`). On the Service Purchase screen, they choose "Paid Immediately" (`Thanh toán ngay` — Cash or Bank), select the cash/bank account, enter the service lines and optional VAT invoice metadata, and post the voucher.

**Why this priority**: Accountants expect one unified "Mua dịch vụ" screen (matching MISA AMIS and FAST Business workflows) rather than switching between separate screens depending on whether a service invoice is paid immediately or on credit.

**Independent Test**: Can be tested by posting an immediately paid service purchase via Cash (`1111`) or Bank (`1121`) and verifying that GL credits the selected cash/bank account (`1111`/`1121`), no open AP payable remains unpaid, and the cash/bank book reflects the disbursement.

**Acceptance Scenarios**:

1. **Given** an open accounting period and an active supplier, **When** the accountant posts a service purchase with payment mode "Cash" (`1111`) or "Bank" (`1121`), **Then** the system posts `Dr Expense/Prepaid + Dr Input VAT / Cr 1111 (or 1121)` without leaving an unpaid open balance in AP Aging.

---

### User Story 4 - Non-Destructive Reversal, Idempotency & Period Lock Enforcement (Priority: P3)

An accountant accidentally submits a service purchase twice or needs to cancel a posted service purchase in an open period. Duplicate submissions with the same idempotency key return the original posted voucher without creating duplicates. Reversing a posted service purchase in an open period creates a linked contra-voucher (`FULL_REVERSAL`) and reverses the AP subledger entry cleanly. Attempting to post or reverse in a closed period is rejected.

**Why this priority**: Financial safety, auditability under Law 88/2015/QH13, and period-lock integrity are non-negotiable for production accounting.

**Independent Test**: Can be tested by re-submitting a service purchase with the same idempotency key, reversing an unallocated service bill, attempting to reverse an already-allocated bill (must be blocked), and attempting to post in a closed period (must be rejected).

**Acceptance Scenarios**:

1. **Given** an already-posted service purchase, **When** the same request is retried with the same idempotency key (even if the period was subsequently closed), **Then** the system returns the original result without creating duplicate ledger or AP entries.
2. **Given** a posted unpaid service purchase that has not yet been settled by an AP payment, **When** an authorized user voids/reverses it in an open period, **Then** the system creates a linked reversal voucher and marks the AP subledger item reversed so GL `331` and AP subledger remain reconciled at zero.
3. **Given** a posted unpaid service purchase that already has an active AP payment allocation, **When** a user attempts to void it, **Then** the system rejects the void until the settlement allocation is voided first.
4. **Given** a closed accounting period, **When** a user attempts to post a new service purchase dated in that period, **Then** the system rejects the request with a period-closed error.

### Edge Cases

- **No Inventory Side Effects**: Service purchases must never create warehouse stock movements, require warehouse selection, or touch inventory valuation balances.
- **Line-Level Validation**: Every service purchase must have at least one line with positive pre-tax amount; lines with zero or negative amounts, missing expense account, or invalid VAT rate must be rejected.
- **Control Account Integrity**: Only valid detail accounts (`is_detail = true`) from the active company's Chart of Accounts (TT99 or TT133) may be selected for expense/prepaid/VAT/payable/cash lines.
- **Multi-Tab / Client Switch Safety**: Switching client companies or logging out must immediately clear any cached supplier lists, accounts, or draft form state so data never leaks between clients.
- **Non-Deductible / KCT VAT**: Supporting `0%`, `5%`, `8%`, `10%`, and `KCT` (exempt/non-taxable) VAT rates, where `KCT` or `0%` produces zero VAT line (`1331`) without failing double-entry balance.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST provide a dedicated Service Purchase ("Mua dịch vụ") capability accessible from the Purchases navigation group, clearly distinct from Goods Purchase ("Mua hàng").
- **FR-002**: System MUST support both payment modes on a Service Purchase: **Credit / Unpaid** (`Chưa thanh toán`, crediting Accounts Payable `331`) and **Immediate Payment** (`Thanh toán ngay`, crediting Cash `1111` or Bank `1121`).
- **FR-003**: System MUST allow multiple service lines per voucher, each specifying a description, a valid detail debit account (supporting expense accounts `641`/`642`, prepaid expense `242`, project/WIP `154`, or other valid detail asset/expense accounts in the company's active COA), pre-tax amount, VAT rate (`0%`, `5%`, `8%`, `10%`, `KCT`), and calculated VAT amount using exact decimal arithmetic.
- **FR-004**: When recording a Credit / Unpaid service purchase, the system MUST atomically record both the General Ledger journal entry (`Cr 331`) and the corresponding Accounts Payable subledger open item (`INCREASE`) in the same transaction so `GL 331` and `AP Subledger` remain 100% reconciled.
- **FR-005**: System MUST support optional Input VAT invoice metadata (`invoice_number`, `invoice_serial`, `invoice_date`, `partner_name`, `partner_tax_code`) and record it so the bill appears on the statutory Input VAT register (`01/GTGT`).
- **FR-006**: System MUST allow importing a Decree 123 / TT78 input XML e-invoice file on the Service Purchase screen to auto-populate supplier (matched by tax code), invoice metadata, service descriptions, pre-tax amounts, and VAT rates.
- **FR-007**: System MUST enforce server-side idempotency on Service Purchase creation (returning the existing voucher on identical retry, rejecting payload mismatches with conflict error, and allowing idempotent retries even after period close).
- **FR-008**: System MUST reject posting or reversing Service Purchases in closed accounting periods.
- **FR-009**: System MUST support non-destructive reversal (`FULL_REVERSAL`) of unallocated Service Purchases in open periods, reversing both GL entries and AP subledger entries atomically, and blocking reversal if an active AP payment allocation exists.
- **FR-010**: System MUST record an atomic audit log entry for every Service Purchase creation and reversal.
- **FR-011**: System MUST provide a structured 3-tab Service Purchase UI matching the application's MISA AMIS / FAST Business design standard: Tab 1 (Hạch toán dịch vụ), Tab 2 (Hóa đơn GTGT & XML HĐĐT), and Tab 3 (Diễn giải & Tham chiếu), plus an explicit "Cannot find supplier?" / quick navigation or clear guidance without leaving the workflow broken.

### Key Entities *(include if feature involves data)*

- **Service Purchase Voucher**: A posted accounting voucher (`PURCHASE` / `SERVICE_PURCHASE` document type) containing header attributes (posting date, voucher number, supplier, payment mode, due date, description) and balanced debit/credit lines without inventory movements.
- **Service Line**: A line item representing a non-inventory service charge with description, target debit account (`642`/`641`/`242`/`154`/etc.), pre-tax amount, VAT rate, VAT amount, and optional VAT account (`1331`).
- **AP Subledger Entry**: An Accounts Payable open-item record (`331`) linked to the voucher and supplier, enabling AP Aging, Open Invoices listing, and AP Payment allocation.
- **Input E-Invoice Metadata**: Statutory VAT invoice attributes (`invoice_number`, `invoice_serial`, `invoice_date`, seller tax code and name) linked to the voucher for `01/GTGT` tax reporting.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can record an unpaid or immediately paid service invoice (including XML e-invoice import) in under 60 seconds without manually typing debit/credit `331` or `1331` accounting lines.
- **SC-002**: 100% of unpaid Service Purchases posted through this feature appear immediately in AP Open Invoices, AP Aging, and Supplier Balance views, and keep `GL 331` vs `AP Subledger` variance at exact `0.00` so Period Closing is never blocked by service bills.
- **SC-003**: Re-submitting an identical Service Purchase request (idempotent retry) produces zero duplicate vouchers and zero duplicate AP subledger entries (100% idempotency).
- **SC-004**: 100% of monetary calculations (line totals, VAT amounts, grand totals) use exact decimal arithmetic with zero floating-point rounding drift.

## Assumptions

- Existing master data (Suppliers in `partners`, Chart of Accounts in `accounts` under TT99 or TT133, and open Accounting Periods) are already configured for the active client company.
- Existing XML e-invoice parser (`INPUT` mode) supports standard Vietnamese Decree 123 / TT78 XML structure and will be reused without building a new XML parser.
- Existing AP Payment (`Chi trả nhà cung cấp`) and Void/Reversal mechanisms will be extended or reused where needed rather than duplicated.
- Multi-currency foreign exchange service purchases and automated `242` prepaid amortization schedule auto-generation from a service bill are out of scope for this initial slice (accountants can post to `242` and manage amortization schedules in the existing Prepaid module).
