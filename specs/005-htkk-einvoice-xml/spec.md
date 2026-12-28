# Feature Specification: HTKK XML Export & E-Invoice XML Import

**Feature Branch**: `005-htkk-einvoice-xml`

**Created**: 2026-12-28

**Status**: Draft

**Input**: User description: "HTKK XML + E-Invoice XML"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Export 01/GTGT VAT Declaration XML for HTKK (Priority: P1)

As a Vietnamese accountant, I want to export the monthly/quarterly VAT declaration (`Tờ khai 01/GTGT`) and itemized input/output VAT schedules (`Bảng kê 01-1/GTGT`, `01-2/GTGT`) as an HTKK-compatible XML file directly from posted ledger data so I can import and submit it to `thuedientu.gdt.gov.vn` without re-keying invoices into HTKK desktop.

**Why this priority**: Mandatory monthly/quarterly statutory filing for every Vietnamese SME; eliminates manual re-entry of hundreds of invoices and prevents transcription errors.

**Independent Test**: Given a client with posted input (`133*`) and output (`3331*`) VAT vouchers including e-invoice metadata in a period, triggering the `01/GTGT` XML export produces a valid UTF-8 XML file whose tax period, company Tax Code (`MST`), total taxable base, input VAT, output VAT, and net payable/deductible match the period's VAT Summary and VAT Ledger exactly.

**Acceptance Scenarios**:

1. **Given** an active client with posted sales and purchase vouchers in period `2026-12`, **When** the accountant exports `01/GTGT` XML for `2026-12`, **Then** the system downloads a `.xml` file containing the taxpayer header (`MST`, legal name, period), `01/GTGT` summary indicators (`[21]`..`[43]`), and itemized `Bảng kê` rows matching posted `POSTED`/`REVERSED` net amounts.
2. **Given** a voucher that was fully reversed (`REVERSED` + `FULL_REVERSAL` contra voucher), **When** `01/GTGT` XML is exported, **Then** the net VAT impact of the cancelled transaction equals zero and does not overstate input or output VAT.
3. **Given** a period with zero VAT transactions, **When** the accountant exports `01/GTGT` XML, **Then** the system still produces a valid zero-filing (`Không phát sinh`) XML document with `0` totals.

---

### User Story 2 - Import Input E-Invoice XML to Pre-Fill Purchase/Expense Vouchers (Priority: P1)

As a Vietnamese accountant, I want to upload a standard Vietnamese e-invoice `.xml` file (NĐ 123/2020/NĐ-CP & TT 78/2021/TT-BTC `<HDon>` format) from a vendor or the General Department of Taxation (TCT) portal so the system parses seller identity, invoice serial/number/date, line items, VAT rates, and totals into a ready-to-review Purchase or Expense voucher draft.

**Why this priority**: Cuts 70–80% of daily data entry for accounting service firms and guarantees 100% accuracy on `MST`, `Ký hiệu`, `Số hóa đơn`, and tax amounts.

**Independent Test**: Uploading a valid TT 78/2021 `<HDon>` XML file returns parsed structured header + line items, matches or flags an unknown supplier by `MST`, checks for duplicate `(partner_tax_code, invoice_serial, invoice_no)`, and pre-populates the voucher/purchase form without auto-posting until the accountant confirms.

**Acceptance Scenarios**:

1. **Given** a valid TT 78/2021 e-invoice XML file whose seller `MST` matches an existing supplier in the active client, **When** the accountant uploads the XML, **Then** the system returns the matched supplier, invoice metadata (`invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`), line items (description, unit, quantity, unit price, VAT rate, VAT amount, line total), and pre-fills the Purchase/Expense entry form.
2. **Given** an e-invoice XML whose seller `MST` does not exist in the client's supplier master, **When** uploaded, **Then** the system still parses all invoice fields and flags `supplier_matched = false` with the seller's legal name, address, and `MST` so the accountant can create or map the supplier in one step.
3. **Given** an e-invoice XML whose `(partner_tax_code, invoice_serial, invoice_no)` already exists on an active (`POSTED`) voucher for the client, **When** uploaded, **Then** the system returns a clear duplicate-invoice warning referencing the existing voucher number to prevent double-claiming input VAT.
4. **Given** a malformed, non-UTF8/corrupted, or non-`<HDon>` XML file, **When** uploaded, **Then** the system rejects it with a clear `422` validation error without mutating any database state.

---

### User Story 3 - Export Annual Financial Statements (`BCTC`) XML for HTKK (Priority: P2)

As a Vietnamese accountant, I want to export the annual Financial Statements (`B 01-DN`, `B 02-DN`, `B 03-DN`) in HTKK-compatible XML format so year-end statutory packages can be imported directly into HTKK for annual tax finalization.

**Why this priority**: Essential for year-end compliance (`90` days after fiscal year end), reusing the already-implemented `B 01-DN`, `B 02-DN`, and `B 03-DN` calculations.

**Independent Test**: Given a fiscal year with posted closing entries, exporting `BCTC` XML generates a valid XML document containing `B 01-DN` and `B 02-DN` indicator codes and exact integer VND amounts matching the UI/API financial statements.

**Acceptance Scenarios**:

1. **Given** a client with balanced financial statements as of `2026-12-31`, **When** the accountant exports `BCTC` XML for fiscal year `2026`, **Then** the system returns a valid HTKK `BCTC` XML file containing `B 01-DN` and `B 02-DN` (and `B 03-DN` if available) indicator values matching the reported figures.
2. **Given** an unbalanced `B 01-DN` (`total_assets != total_liabilities + total_equity`), **When** `BCTC` XML export is requested, **Then** the system blocks export with a clear validation error explaining the imbalance.

---

### User Story 4 - Import Output E-Invoice XML for Sales Bookkeeping (Priority: P2)

As an accounting firm bookkeeper whose client issues e-invoices on an external portal (meInvoice, VNPT, Viettel), I want to upload an output `<HDon>` XML file to pre-fill a Sales invoice/voucher, including automatic buyer `MST` matching and duplicate `(invoice_serial, invoice_no)` checking.

**Why this priority**: Many SMEs issue sales invoices externally and hand `.xml` archives to their accounting firm at month-end.

**Independent Test**: Uploading an output `<HDon>` XML matches buyer `MST` against customers (`131`), checks duplicate `(invoice_serial, invoice_no)` among sales vouchers, and pre-fills the Sales entry form.

**Acceptance Scenarios**:

1. **Given** a valid `<HDon>` XML where the buyer `MST` matches an existing customer, **When** uploaded in Sales XML import mode, **Then** the system pre-fills the customer, invoice metadata, revenue lines, and output VAT (`3331*`).

---

### Edge Cases

- **Duplicate Invoice After Reversal**: If an original voucher with `(partner_tax_code, invoice_serial, invoice_no)` was fully reversed (`REVERSED`), re-importing that same invoice XML MUST be allowed (not blocked as an active duplicate).
- **Large XML / XXE / Billion-Laughs Attacks**: XML parser MUST disable external entity resolution (XXE) and enforce strict file size limits (e.g., max 5 MB per XML upload) to prevent DoS.
- **Decimal Precision**: All amounts parsed from XML (`SLuong`, `DGia`, `ThTien`, `TSuat`, `TThue`, `TgTTTBSo`) MUST be parsed directly into exact decimal strings (`NUMERIC(18,4)` / `Decimal`), never through binary floating-point.
- **Missing Optional XML Tags**: Standard `<HDon>` files from different vendors (MISA, VNPT, Viettel, BKAV) sometimes omit `<KHMSHDon>` or wrap tax rate as `"10%"`, `"8%"`, `"KCT"`, or `"KKKNT"`; parser MUST normalize tax rate tokens safely.
- **Quarter vs Month `01/GTGT` Period**: Accountant may file VAT monthly (`2026-12`) or quarterly (`2026-Q4`); HTKK XML export MUST support both monthly and quarterly period selection.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST export an HTKK-compatible UTF-8 XML file for `Tờ khai 01/GTGT` (including period metadata, company `MST`, summary indicators, and input/output VAT schedule rows) for a selected month or quarter.
- **FR-002**: System MUST export an HTKK-compatible UTF-8 XML file for annual Financial Statements (`BCTC` under TT 99/2025/TT-BTC: `B 01-DN`, `B 02-DN`, `B 03-DN`) for a selected fiscal year, blocking export if `B 01-DN` is unbalanced.
- **FR-003**: System MUST accept standard Vietnamese e-invoice `.xml` files (NĐ 123/2020/NĐ-CP & TT 78/2021/TT-BTC `<HDon>` schema) up to 5 MB and reject malformed or unsafe (XXE) XML payloads with `422`.
- **FR-004**: System MUST extract from uploaded `<HDon>` XML: `invoice_serial` (`KHMSHDon` + `KHHDon`), `invoice_no` (`SHDon`), `invoice_date` (`NLap`), seller/buyer `MST`, legal name, address, currency, line items (name, UOM, quantity, unit price, discount, VAT rate, line amount), and invoice totals (`TgTCThue`, `TgTThue`, `TgTTTBSo`) using exact decimal representation.
- **FR-005**: System MUST check for duplicate active vouchers matching `(partner_tax_code, invoice_serial, invoice_no)` (excluding `REVERSED` / `FULL_REVERSAL` cancelled pairs) and return a duplicate warning with the existing voucher number.
- **FR-006**: System MUST match counterparty `MST` against existing Suppliers (for `INPUT` mode) or Customers (for `OUTPUT` mode) and return `partner_matched` + matched partner ID when found.
- **FR-007**: System MUST NOT auto-post vouchers on XML upload; XML parsing MUST return a structured preview/draft payload that populates the Purchase, Expense, or Sales form for accountant verification before posting.
- **FR-008**: All XML export and import operations MUST enforce active client context (`ActiveClient::resolve`), authenticated session, and atomic audit logging for exports/imports where applicable.

### Key Entities

- **HtkkVatReturnXml**: Rendered `01/GTGT` XML document containing taxpayer header (`MST`, legal name, period type month/quarter), summary tax indicators, and itemized `Bảng kê` lines.
- **HtkkBctcXml**: Rendered annual `BCTC` XML document containing `B 01-DN`, `B 02-DN`, and `B 03-DN` indicator-value pairs.
- **ParsedEInvoiceDto**: Non-persistent structured preview extracted from `<HDon>` XML: invoice metadata, seller/buyer party info, matched partner ID (if any), duplicate voucher warning (if any), normalized line items, and exact decimal totals.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Exported `01/GTGT` XML and `BCTC` XML pass structural schema validation and match UI/API VAT & Financial Statement totals to 0 VND discrepancy.
- **SC-002**: Uploading a valid TT 78/2021 `<HDon>` XML file from major Vietnamese providers (MISA meInvoice, VNPT, Viettel, BKAV) parses header and line items with 100% exact decimal accuracy in under 1 second.
- **SC-003**: Duplicate e-invoice `(partner_tax_code, invoice_serial, invoice_no)` detection catches 100% of active duplicates while allowing re-import after full reversal.
- **SC-004**: Accountants can pre-fill a Purchase or Sales voucher from an `.xml` file with zero manual re-typing of invoice serial, number, date, counterparty `MST`, or tax amounts.

## Assumptions

- Outbound e-invoice issuance (signing with USB Token/HSM and transmitting to TCT via meInvoice/VNPT/Viettel APIs) is out of scope for this feature; clients issue sales invoices on their existing portal and import `.xml` files when needed.
- HTKK XML export targets the standard General Department of Taxation (TCT) XML envelope (`<HSoThueDTu>`) used by HTKK 5.x for `01/GTGT` and `BCTC`.
- Existing `vouchers` columns (`invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`) from migration `0015_master_data_and_einvoice.sql` are reused; no physical deletion of vouchers is introduced.
