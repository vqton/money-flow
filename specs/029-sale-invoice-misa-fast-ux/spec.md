# Feature Specification: Multi-Line Sales Invoice & E-Invoice UX (Nâng cấp Bán hàng)

**Feature Branch**: `029-sale-invoice-misa-fast-ux`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: User description: "Upgrade Goods Sales (Bán hàng) to MISA AMIS / FAST Business 3-tab multi-line UX with inventory issue & COGS recognition, credit (131) or immediate cash/bank collection (1111/1121), output VAT metadata (01/GTGT), Decree 123 OUTPUT XML e-invoice import, and full AR subledger & period-close reconciliation."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Post Multi-Line Credit Sales Invoice with Inventory Issue & COGS (Priority: P1)

An accountant records a goods sale to a customer containing multiple inventory items from a warehouse on credit terms (`131`). On the Sales Invoice screen, they select the Customer, Warehouse, and Posting Date, choose "Credit / Unpaid" (`Chưa thu tiền`), add multiple item lines (item, quantity, unit selling price, revenue account, VAT rate), enter VAT invoice metadata, and post the invoice.

**Why this priority**: Real B2B/SME sales invoices almost always include multiple SKU lines on a single VAT invoice. Posting one atomic voucher that records revenue (`Cr 5111`), output VAT (`Cr 3331`), receivable (`Dr 131` + AR subledger open item), COGS (`Dr 632 / Cr 156`), and warehouse stock issues prevents fragmented vouchers and keeps Inventory, GL, and AR reconciled.

**Independent Test**: Can be fully tested by posting a 2-line credit sales invoice for stocked items, verifying that warehouse inventory quantities decrease accurately, GL records balanced revenue + VAT + COGS lines, AR Open Invoices shows the receivable for that customer, and `01/GTGT` metadata is saved.

**Acceptance Scenarios**:

1. **Given** an open accounting period, an active customer, and sufficient warehouse stock for two items, **When** the accountant posts a multi-line credit sales invoice, **Then** the system atomically records revenue (`Cr 5111`), output VAT (`Cr 3331`), receivable (`Dr 131`), COGS (`Dr 632 / Cr 156`), deducts stock from both items, and creates an AR open item for the customer.
2. **Given** a multi-line sales invoice where one item has insufficient stock in the selected warehouse, **When** the accountant attempts to post, **Then** the system rejects the entire invoice without deducting stock from any other line or posting partial GL/AR entries.

---

### User Story 2 - Import Decree 123 / TT78 Output XML E-Invoice for Goods Sale (Priority: P2)

An accountant uploads an issued Decree 123 / TT78 output XML e-invoice on the Sales Invoice screen. The system extracts the buyer tax code (matching an existing customer or alerting if missing), invoice serial, invoice number, invoice date, and item line descriptions, quantities, unit prices, and VAT rates, pre-filling the multi-line form.

**Why this priority**: Reusing the existing output XML parser eliminates manual re-entry of multi-line invoices and reduces VAT declaration errors.

**Independent Test**: Can be tested by importing a multi-line output XML e-invoice on the Sales Invoice screen and verifying that header invoice fields, matched customer, and line quantities/prices/VAT rates populate accurately.

**Acceptance Scenarios**:

1. **Given** a valid output XML e-invoice whose buyer tax code matches an existing customer, **When** the accountant imports the XML on the Sales Invoice screen, **Then** the customer, invoice metadata, and line quantities/prices/VAT rates are pre-filled automatically.
2. **Given** an output XML e-invoice whose buyer tax code is not registered in the customer directory, **When** the accountant imports the XML, **Then** the system alerts the user clearly while preserving the extracted buyer name and tax code.

---

### User Story 3 - Immediate Cash / Bank Collection on Goods Sale (Priority: P2)

An accountant records a retail or immediate-payment goods sale collected in Cash (`1111`) or Bank Transfer (`1121`). On the Sales Invoice screen, they choose "Collected Immediately" (`Thu tiền ngay` — Cash or Bank), select the cash/bank account, and post the invoice without creating an unpaid AR receivable.

**Why this priority**: Matches MISA AMIS and FAST Business unified Sales Invoice workflows where cash/bank sales and credit sales share one screen.

**Independent Test**: Can be tested by posting a multi-line goods sale with `CASH` (`1111`) or `BANK` (`1121`) collection mode and verifying GL debits `1111`/`1121`, stock/COGS updates normally, and zero unpaid AR open items are created.

**Acceptance Scenarios**:

1. **Given** an open accounting period and sufficient stock, **When** the accountant posts a multi-line sales invoice with collection mode "Cash" (`1111`) or "Bank" (`1121`), **Then** the system debits the selected cash/bank account instead of `131`, issues inventory and posts COGS, and leaves zero open AR balance.

---

### User Story 4 - Idempotency After Stock Depletion & Period Lock Integrity (Priority: P3)

An accountant retries submitting a multi-line sales invoice with the same idempotency key (even after stock has subsequently been depleted or the period has been closed). The system returns the original posted invoice without deducting stock again or creating duplicate entries. New invoices in closed periods are rejected.

**Why this priority**: Preventing double stock deduction and double revenue recognition on network retries is critical for production inventory and financial integrity.

**Independent Test**: Can be tested by posting a multi-line sales invoice that depletes remaining stock, retrying the exact same payload with the same idempotency key (must replay `200 OK` rather than failing with insufficient stock), retrying with a modified payload (must reject as conflict), and attempting a new sale in a closed period (must reject).

**Acceptance Scenarios**:

1. **Given** a posted sales invoice that consumed all remaining stock of an item, **When** the identical request is retried with the same idempotency key, **Then** the system returns the original result without failing stock checks or creating duplicate entries.
2. **Given** a closed accounting period, **When** a user attempts to post a new sales invoice in that period, **Then** the system rejects it with a period-closed error.

### Edge Cases

- **Deadlock-Free Multi-Item Stock Locking**: Concurrent multi-line sales invoices sharing overlapping items must lock items in deterministic order after period-lock verification to prevent database deadlocks.
- **Per-Line VAT & Exempt (`KCT`) Support**: Supporting multiple VAT rates (`0%`, `5%`, `8%`, `10%`, `KCT`) across lines on the same sales invoice with exact decimal rounding.
- **Duplicate Item Lines**: Merging or handling duplicate item selections in the same invoice cleanly without corrupting inventory movement or balance updates.
- **Backward Compatibility**: Existing single-line sales entry workflows and sales return workflows (`521`) must continue to operate without regression.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST support posting multi-line goods sales invoices atomically (1..N stocked items per invoice) from a single warehouse.
- **FR-002**: System MUST support both **Credit / Unpaid** (`Chưa thu tiền`, debiting `131` and creating an AR subledger `INCREASE` entry) and **Immediate Collection** (`Thu tiền ngay`, debiting Cash `111*` or Bank `112*` with zero AR open item).
- **FR-003**: System MUST validate stock availability for every item line, deduct inventory balances, record `ISSUE` inventory movements, and post COGS (`Dr 632 / Cr 156` using each item's configured inventory/COGS accounts) atomically in the same transaction.
- **FR-004**: System MUST check idempotency before stock locking/deduction and before period-lock rejection so identical retries after stock depletion or period close still return the original posted invoice.
- **FR-005**: System MUST support optional Output VAT e-invoice metadata (`invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`) and Decree 123 / TT78 `OUTPUT` XML e-invoice import.
- **FR-006**: System MUST compute all line amounts, per-line VAT (`0%`, `5%`, `8%`, `10%`, `KCT`), COGS values, and grand totals using exact decimal arithmetic with zero floating-point drift.
- **FR-007**: System MUST record an atomic audit log entry for every posted multi-line sales invoice.
- **FR-008**: System MUST upgrade the Goods Sales UI to a structured 3-tab layout matching MISA AMIS / FAST Business (`1. Hàng tiền & Xuất kho`, `2. Hóa đơn GTGT & XML HĐĐT`, `3. Diễn giải & Tham chiếu`) with date-aware period-lock enforcement and explicit error alerts.

### Key Entities *(include if feature involves data)*

- **Multi-Line Sales Invoice**: A posted voucher combining customer, warehouse, collection mode (`CREDIT`/`CASH`/`BANK`), e-invoice metadata, and 1..N item lines.
- **Sales Invoice Line**: Item reference, quantity (`> 0`), unit selling price (`>= 0`), target revenue account (`5111`/`5112`/etc.), VAT rate (`0/5/8/10/KCT`), and optional exact VAT override.
- **Inventory Issue & COGS**: Per-line `ISSUE` movement and proportional/moving-average COGS recognition (`Dr 632 / Cr 156`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can post a multi-item goods sales invoice (credit or cash/bank, with optional XML e-invoice import) in one submission in under 60 seconds.
- **SC-002**: 100% of credit sales invoices keep `GL 131` vs `AR Subledger` and `GL 156` vs `Inventory Balances` reconciled with exact `0.00` variance.
- **SC-003**: 100% of idempotent retries after stock depletion or period close return the original invoice without duplicate stock deductions or GL entries.
- **SC-004**: 100% of monetary and quantity calculations use exact decimal arithmetic with zero floating-point rounding drift.

## Assumptions

- Existing master data (Customers, Warehouses, Items with inventory/COGS/revenue accounts, COA under TT99 or TT133, and Accounting Periods) are configured.
- Existing `POST /api/v1/trading/sales` endpoint remains intact for backward compatibility with existing tests/callers while the upgraded UI uses the new multi-line sales invoice endpoint.
- Existing `OUTPUT` XML e-invoice parser is reused without modification.
