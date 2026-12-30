# Feature Specification: Service Sale Voucher (Bán dịch vụ)

**Feature Branch**: `028-service-sale-voucher`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: User description: "Create dedicated Service Sale (Bán dịch vụ) capability for non-inventory service revenue invoices in Vietnamese SME accounting, supporting credit receivable (131) and immediate cash/bank receipt (111/112), revenue routing (5113/5111/5118/711), output VAT (3331/33311) and Decree 123 XML e-invoice import (OUTPUT), and full AR subledger & period-close reconciliation."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Record Unpaid Service Sales Invoice (Ghi nhận bán dịch vụ chưa thu tiền) (Priority: P1)

An accountant issues a B2B service invoice (e.g., consulting, software maintenance, design, rental, agency fee, or logistics service) on credit terms. They open the Service Sale screen, select the Customer, choose "Credit / Unpaid" (`Chưa thu tiền`), enter the service description, revenue account (such as `5113`, `5111`, `5118`, or `711`), pre-tax revenue amount, and output VAT rate, plus the VAT invoice metadata, and post the voucher.

**Why this priority**: Service businesses and trading/service hybrids issue non-inventory B2B invoices on credit (`131`) every day. Without a dedicated Service Sale workflow that posts both General Ledger revenue/VAT entries and Accounts Receivable subledger open items atomically, unpaid service invoices break AR Aging, Customer Receipt settlement (`Thu tiền khách hàng`), and Period Closing reconciliation (`GL 131` vs `AR Subledger`).

**Independent Test**: Can be fully tested by posting an unpaid service sale for a customer, verifying that the General Ledger balances (`Dr Accounts Receivable == Cr Revenue + Cr Output VAT`), verifying that the invoice appears immediately in AR Open Invoices / AR Aging / Customer Balance, settling it later via an AR Receipt voucher, and verifying that Period Close reconciliation passes.

**Acceptance Scenarios**:

1. **Given** an open accounting period and an active customer, **When** the accountant posts an unpaid service sale with revenue lines (`5113`) and output VAT (`3331`/`33311`), **Then** the system records a balanced General Ledger voucher (`Dr 131`), creates a corresponding open receivable item for that customer, and displays the invoice in AR Aging and Open Invoices for future collection.
2. **Given** an unpaid service sale with output VAT metadata (invoice number, serial, date, customer tax code), **When** the accountant views the Output VAT Sales Register (`01-1/GTGT`), **Then** the service invoice appears with accurate pre-tax revenue, VAT rate, and VAT amount.
3. **Given** an unpaid service sale posted for a customer, **When** the accountant later creates an AR Receipt (`Thu tiền khách hàng`) for that customer, **Then** the service invoice is selectable for allocation and its remaining receivable balance decreases accordingly.

---

### User Story 2 - Import Decree 123 / TT78 Output XML E-Invoice for Service Sale (Priority: P2)

An accountant exports or receives an issued electronic invoice XML file for a service rendered. On the Service Sale screen, they upload or select the XML file, and the system automatically extracts the buyer tax code (matching an existing customer or alerting if missing), invoice number, serial, invoice date, service line descriptions, pre-tax amounts, and VAT rates so the accountant only needs to verify or adjust the target revenue account before posting.

**Why this priority**: Reusing the existing output e-invoice XML parser eliminates manual re-entry of invoice serials, buyer tax codes, and line amounts, preventing typos on VAT declarations.

**Independent Test**: Can be tested by importing a valid output XML e-invoice on the Service Sale screen and verifying that header invoice fields, matched customer, and service/VAT lines populate accurately with exact decimal precision.

**Acceptance Scenarios**:

1. **Given** a valid output XML e-invoice whose buyer tax code matches an existing customer, **When** the accountant imports the XML on the Service Sale screen, **Then** the customer, invoice number, invoice serial, invoice date, service lines, and VAT rates are pre-filled automatically.
2. **Given** an output XML e-invoice whose buyer tax code does not exist in the customer directory, **When** the accountant imports the XML, **Then** the system clearly alerts the user that the customer is not yet registered while still displaying the extracted buyer name and tax code.

---

### User Story 3 - Record Immediately Collected Service Sale (Bán dịch vụ thu tiền ngay bằng Tiền mặt / Tiền gửi) (Priority: P2)

An accountant records a service sale that is paid immediately at the time of invoicing (via Cash `1111` or Bank Transfer `1121`). On the Service Sale screen, they choose "Collected Immediately" (`Thu tiền ngay` — Cash or Bank), select the cash/bank account, enter the service lines and optional VAT invoice metadata, and post the voucher.

**Why this priority**: Accountants expect one unified "Bán dịch vụ" screen (matching MISA AMIS and FAST Business workflows) rather than switching between separate screens depending on whether the customer pays immediately or on credit.

**Independent Test**: Can be tested by posting an immediately collected service sale via Cash (`1111`) or Bank (`1121`) and verifying that GL debits the selected cash/bank account (`1111`/`1121`), no open AR receivable remains unpaid, and the cash/bank book reflects the receipt.

**Acceptance Scenarios**:

1. **Given** an open accounting period and an active customer, **When** the accountant posts a service sale with collection mode "Cash" (`1111`) or "Bank" (`1121`), **Then** the system posts `Dr 1111 (or 1121) / Cr Revenue + Cr Output VAT` without leaving an unpaid open balance in AR Aging.

---

### User Story 4 - Non-Destructive Reversal, Idempotency & Period Lock Enforcement (Priority: P3)

An accountant accidentally submits a service sale twice or needs to cancel a posted service sale in an open period. Duplicate submissions with the same idempotency key return the original posted voucher without creating duplicates. Reversing a posted service sale in an open period creates a linked contra-voucher (`FULL_REVERSAL`) and reverses the AR subledger entry cleanly. Attempting to post or reverse in a closed period is rejected.

**Why this priority**: Financial safety, auditability under Law 88/2015/QH13, and period-lock integrity are non-negotiable for production accounting.

**Independent Test**: Can be tested by re-submitting a service sale with the same idempotency key, reversing an uncollected service invoice, attempting to reverse an already-collected invoice (must be blocked), and attempting to post in a closed period (must be rejected).

**Acceptance Scenarios**:

1. **Given** an already-posted service sale, **When** the same request is retried with the same idempotency key (even if the period was subsequently closed), **Then** the system returns the original result without creating duplicate ledger or AR entries.
2. **Given** a posted unpaid service sale that has not yet been settled by an AR receipt, **When** an authorized user voids/reverses it in an open period, **Then** the system creates a linked reversal voucher and marks the AR subledger item reversed so GL `131` and AR subledger remain reconciled at zero.
3. **Given** a posted unpaid service sale that already has an active AR receipt allocation, **When** a user attempts to void it, **Then** the system rejects the void until the receipt allocation is voided first.
4. **Given** a closed accounting period, **When** a user attempts to post a new service sale dated in that period, **Then** the system rejects the request with a period-closed error.

### Edge Cases

- **No Inventory Side Effects**: Service sales must never create warehouse stock issue movements, require warehouse selection, calculate COGS, or touch inventory valuation balances.
- **Line-Level Validation**: Every service sale must have at least one line with positive pre-tax revenue amount; lines with zero or negative amounts, missing revenue account, or invalid VAT rate must be rejected.
- **Control Account Integrity**: Only valid detail accounts (`is_detail = true`) from the active company's Chart of Accounts (TT99 or TT133) may be selected for revenue, output VAT, receivable (`131*`), or cash/bank (`111*`/`112*`) lines.
- **Multi-Tab / Client Switch Safety**: Switching client companies or logging out must immediately clear any cached customer lists, accounts, or draft form state so data never leaks between clients.
- **Exempt / Zero Output VAT**: Supporting `0%`, `5%`, `8%`, `10%`, and `KCT` (exempt/non-taxable) VAT rates, where `KCT` or `0%` produces zero VAT line without failing double-entry balance.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST provide a dedicated Service Sale ("Bán dịch vụ") capability accessible from the Sales navigation group, clearly distinct from Goods Sale ("Bán hàng").
- **FR-002**: System MUST support both collection modes on a Service Sale: **Credit / Unpaid** (`Chưa thu tiền`, debiting Accounts Receivable `131*`) and **Immediate Collection** (`Thu tiền ngay`, debiting Cash `111*` or Bank `112*`).
- **FR-003**: System MUST allow multiple service lines per voucher, each specifying a description, a valid detail credit revenue account (supporting `5113`, `5111`, `5118`, `711`, or other valid detail revenue/income accounts in the company's active COA), pre-tax amount, VAT rate (`0%`, `5%`, `8%`, `10%`, `KCT`), and calculated output VAT amount using exact decimal arithmetic.
- **FR-004**: When recording a Credit / Unpaid service sale, the system MUST atomically record both the General Ledger journal entry (`Dr 131`) and the corresponding Accounts Receivable subledger open item (`INCREASE`) in the same transaction so `GL 131` and `AR Subledger` remain 100% reconciled.
- **FR-005**: System MUST support optional Output VAT invoice metadata (`invoice_number`, `invoice_serial`, `invoice_date`, `partner_name`, `partner_tax_code`) and record it so the invoice appears on the statutory Output VAT register (`01/GTGT`).
- **FR-006**: System MUST allow importing a Decree 123 / TT78 output XML e-invoice file on the Service Sale screen to auto-populate customer (matched by tax code), invoice metadata, service descriptions, pre-tax amounts, and VAT rates.
- **FR-007**: System MUST enforce server-side idempotency on Service Sale creation (returning the existing voucher on identical retry, rejecting payload mismatches with conflict error, and allowing idempotent retries even after period close).
- **FR-008**: System MUST reject posting or reversing Service Sales in closed accounting periods.
- **FR-009**: System MUST support non-destructive reversal (`FULL_REVERSAL`) of unallocated Service Sales in open periods, reversing both GL entries and AR subledger entries atomically, and blocking reversal if an active AR receipt allocation exists.
- **FR-010**: System MUST record an atomic audit log entry for every Service Sale creation and reversal.
- **FR-011**: System MUST provide a structured 3-tab Service Sale UI matching the application's MISA AMIS / FAST Business design standard: Tab 1 (Hạch toán doanh thu), Tab 2 (Hóa đơn GTGT & XML HĐĐT), and Tab 3 (Diễn giải & Tham chiếu).

### Key Entities *(include if feature involves data)*

- **Service Sale Voucher**: A posted accounting voucher containing header attributes (posting date, voucher number, customer, collection mode, due date, description) and balanced debit/credit lines without inventory movements or COGS.
- **Service Revenue Line**: A line item representing a non-inventory service charge with description, target revenue account (`5113`/`5111`/`711`/etc.), pre-tax amount, VAT rate, VAT amount, and output VAT account (`3331`/`33311`).
- **AR Subledger Entry**: An Accounts Receivable open-item record (`131`) linked to the voucher and customer, enabling AR Aging, Open Invoices listing, and AR Receipt allocation.
- **Output E-Invoice Metadata**: Statutory VAT invoice attributes (`invoice_number`, `invoice_serial`, `invoice_date`, buyer tax code and name) linked to the voucher for `01/GTGT` tax reporting.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can record an unpaid or immediately collected service invoice (including XML e-invoice import) in under 60 seconds without manually typing debit/credit `131` or `3331` accounting lines.
- **SC-002**: 100% of unpaid Service Sales posted through this feature appear immediately in AR Open Invoices, AR Aging, and Customer Balance views, and keep `GL 131` vs `AR Subledger` variance at exact `0.00` so Period Closing is never blocked by service invoices.
- **SC-003**: Re-submitting an identical Service Sale request (idempotent retry) produces zero duplicate vouchers and zero duplicate AR subledger entries (100% idempotency).
- **SC-004**: 100% of monetary calculations (line totals, VAT amounts, grand totals) use exact decimal arithmetic with zero floating-point rounding drift.

## Assumptions

- Existing master data (Customers, Chart of Accounts under TT99 or TT133, and open Accounting Periods) are already configured for the active client company.
- Existing XML e-invoice parser (`OUTPUT` mode) supports standard Vietnamese Decree 123 / TT78 XML structure and will be reused without building a new XML parser.
- Existing AR Receipt (`Thu tiền khách hàng`) and Void/Reversal mechanisms will be reused without duplication.
- Multi-currency foreign exchange service sales and automated deferred revenue (`3387`) allocation schedules are out of scope for this initial slice.
