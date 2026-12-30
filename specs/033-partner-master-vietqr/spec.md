# Feature Specification: Customer & Supplier Master Details + VietQR Tax Code Auto-Fill

**Feature Branch**: `033-partner-master-vietqr`

**Created**: 2026-12-30

**Status**: Draft

**Input**: User description: "Upgrade Customer (131) and Supplier (331) master data with 3-tab Create/Edit Drawer (General info + 2-level Vietnamese address, Debt terms & Bank account, Contact & E-Invoice email), edit capability, and 1-click Tax Code (MST) auto-fill via VietQR."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create and Edit 3-Tab Customer & Supplier Profiles (Priority: P1)

An accountant opens the Partner Master Data screen (`Khách hàng 131` / `Nhà cung cấp 331`) and creates or edits a customer or supplier using a 3-tab drawer capturing general identification (code, Tax Code, name, short name, 2-level Vietnamese address: Province/City + Ward/Commune/Street, partner group), credit & banking terms (payment term days, credit limit, bank account number, bank name, branch), and contact / e-invoice delivery details (contact person, title, phone, e-invoice email, notes).

**Why this priority**: Vietnamese statutory invoices (Decree 123/2020/ND-CP) and Circular 99/2025/TT-BTC require accurate buyer/seller names, two-level addresses, bank details, and e-invoice recipient emails; credit terms and limits establish the foundation for payment-term aging and credit control.

**Independent Test**: Create a new customer and edit an existing supplier with all 3 tabs populated; verify all fields persist across page reloads and are isolated per client company.

**Acceptance Scenarios**:

1. **Given** an accountant is on the `Khách hàng (131)` or `Nhà cung cấp (331)` tab, **When** they click `Thêm đối tượng`, fill all 3 tabs (`Thông tin chung`, `Công nợ & Ngân hàng`, `Liên hệ & HĐĐT`), and save, **Then** the partner is created with all extended attributes and appears in the partner list.
2. **Given** an existing customer or supplier row, **When** the accountant clicks `Sửa`, updates the two-level address, payment term days, credit limit, or e-invoice email, and saves, **Then** the updated details are persisted and reflected immediately in the list.
3. **Given** a duplicate partner code within the same client company, **When** saving, **Then** the system rejects the duplicate with a clear validation message.

---

### User Story 2 - 1-Click Tax Code (`MST`) Auto-Fill via VietQR (Priority: P1)

When entering a 10-digit or 13-digit Vietnamese Tax Code (`MST`) in the Partner Drawer, the accountant clicks `Tra cứu MST` to automatically fetch the official company name, short name, and registered tax address, splitting the address into the two-level Vietnamese address fields (`Tỉnh / Thành phố` and `Phường/Xã, Đường, Số nhà`) while allowing manual edits.

**Why this priority**: Eliminates manual typing errors on long Vietnamese company names and addresses during onboarding and daily invoice entry.

**Independent Test**: Enter a valid 10-digit Tax Code, trigger `Tra cứu MST`, and verify official name, short name, and 2-level address populate automatically; simulate an unknown Tax Code or offline network and verify a non-blocking warning appears while manual entry remains enabled.

**Acceptance Scenarios**:

1. **Given** the user enters a valid 10-digit or 13-digit Tax Code and clicks `Tra cứu MST`, **When** the lookup succeeds, **Then** `Tên đối tượng`, `Tên viết tắt`, `Tỉnh / Thành phố`, and `Phường/Xã, Đường, Số nhà` are populated automatically and can be adjusted before saving.
2. **Given** an invalid Tax Code format (not 10 or 13 digits), **When** `Tra cứu MST` is clicked, **Then** the system warns the user without making an external lookup call.
3. **Given** the external lookup service is unreachable (offline mode) or returns no match, **When** `Tra cứu MST` finishes, **Then** the system displays a clear non-blocking warning and preserves any fields already entered manually.

---

### User Story 3 - Searchable Partner List with Address & E-Invoice Columns (Priority: P2)

On the Partner Master Data list, accountants see `Tỉnh / Thành phố`, `Email HĐĐT`, and `Hạn mức / Nợ` alongside code, name, Tax Code, and live `131`/`331` balances, and can search across code, name, or Tax Code and launch `Sửa` directly from any row.

**Why this priority**: Lets reviewers spot missing Tax Codes, addresses, or e-invoice emails at a glance before issuing Decree 123 e-invoices.

**Independent Test**: Render the Partner list with populated partners and verify search filtering, new columns, error alerts, and edit drawer opening.

**Acceptance Scenarios**:

1. **Given** partners exist with `Tỉnh / Thành phố` and `Email HĐĐT`, **When** the user views the `Khách hàng (131)` or `Nhà cung cấp (331)` tab, **Then** those columns render cleanly alongside live balances.
2. **Given** the user enters a Tax Code or name in the search box, **When** filtering runs, **Then** only matching customers or suppliers remain visible.

---

### Edge Cases

- **Offline / air-gapped deployment**: Tax lookup fails gracefully with a warning; creating/editing partners never depends on internet connectivity.
- **Zero or negative credit limit / payment days**: Negative payment days or negative credit limits are rejected; `0` means no limit / immediate payment.
- **Address without comma delimiters**: If the returned registered address has fewer than two comma-separated segments, the full string is placed in `Phường/Xã, Đường, Số nhà` so no text is lost.
- **Client switching**: Switching client companies resets all open partner drawer state and search filters.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST store extended attributes for both Customers (`131`) and Suppliers (`331`): `short_name`, `province`, `ward_street`, `partner_group`, `payment_term_days`, `credit_limit`, `bank_account`, `bank_name`, `bank_branch`, `contact_name`, `contact_title`, `phone`, `email`, and `notes`.
- **FR-002**: The system MUST support updating existing customers and suppliers (in addition to creating them) with atomic audit logging.
- **FR-003**: Partner addresses MUST follow the two-level Vietnamese administrative structure (`Tỉnh / Thành phố` and `Phường/Xã, Đường, Số nhà`).
- **FR-004**: Monetary credit limits (`credit_limit`) MUST use exact decimal representation (zero floating-point arithmetic) and reject negative values.
- **FR-005**: The system MUST provide a Tax Code (`MST`) lookup capability backed by the VietQR business registry lookup that validates 10-digit or 13-digit Tax Codes, returns official name, short name, and address, and degrades gracefully with a clear error/warning when offline or not found.
- **FR-006**: The Partner Drawer MUST organize inputs into three tabs (`Thông tin chung`, `Công nợ & Ngân hàng`, `Liên hệ & HĐĐT`), include a `Tra cứu MST` action in Tab 1, and support both Create and Edit modes.
- **FR-007**: The Partner List MUST display `Tỉnh / Thành phố` and `Email HĐĐT` columns, support search by code/name/Tax Code, provide a `Sửa` action on each row, and display explicit error alerts on query failure without sample fallbacks.

### Key Entities

- **Partner Profile (Customer / Supplier)**: Master entity for a trading counterparty (`131` or `331`) scoped to one client company, containing identification, two-level address, credit/banking terms, and e-invoice contact metadata.
- **Tax Registry Lookup Result**: Transient lookup record containing official Tax Code, legal name, short name, and registered address used to pre-fill a partner form.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can onboard a new corporate customer or supplier using a 10-digit Tax Code in under 20 seconds without manually typing the legal name or address.
- **SC-002**: 100% of extended partner attributes (2-level address, credit limit, bank details, e-invoice email) persist accurately and remain isolated per client company.
- **SC-003**: Offline environments continue to create and edit 100% of partner records with zero blocking errors when external lookup is unavailable.

## Assumptions

- External Tax Code lookup uses VietQR's public business lookup endpoint (`GET /v2/business/{taxCode}`) proxied through the backend so CORS, timeouts, and error mapping are controlled uniformly.
- Existing `customers` and `suppliers` tables retain their primary keys and unique `(company_id, code)` constraints; new fields are nullable or defaulted so existing records remain valid without data backfill.
