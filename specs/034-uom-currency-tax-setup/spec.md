# Feature Specification: UOM Lifecycle, Currency Exchange Rates & Statutory Tax Reference

**Feature Branch**: `034-uom-currency-tax-setup`

**Created**: 2026-12-30

**Status**: Draft

**Input**: User description: "MISA AMIS + FAST Business inspired UOM (Đơn vị tính), Currency & Exchange Rates (Loại tiền & Tỷ giá), Read-only Statutory Tax Reference (Biểu thuế GTGT/TNCN), and Admin Tax Policy timeline enhancements."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Manage Client Units of Measure (`Đơn vị tính`) (Priority: P1)

An accountant opens the Warehouses & UOM setup screen, switches to `Đơn vị tính (ĐVT)`, searches existing units, creates new client-specific units (`CAI`, `HOP`, `KG`), edits unit names, and deactivates (`Ngừng sử dụng`) or reactivates units without physically deleting historical records.

**Why this priority**: Every inventory item and purchase/sales invoice depends on clean, standardized UOMs; non-destructive deactivation prevents breaking historical invoices while keeping dropdowns tidy.

**Independent Test**: Create a new UOM, edit its display name, deactivate it (`is_active = false`), verify it remains visible in the UOM management list with `Ngừng sử dụng` status, and reactivate it.

**Acceptance Scenarios**:

1. **Given** an accountant is on the `Đơn vị tính (ĐVT)` tab, **When** they create a UOM with code and name, **Then** it is saved for the active client company and appears in the list.
2. **Given** an existing UOM, **When** the user edits its name or toggles `Ngừng sử dụng` / `Kích hoạt lại`, **Then** the updated state persists with an audit entry and never physically deletes the record.
3. **Given** a duplicate UOM code within the same client company, **When** saving, **Then** the system rejects the duplicate with a clear validation message.

---

### User Story 2 - Manage Currencies & Daily Exchange Rates (`Loại tiền & Tỷ giá`) (Priority: P1)

An accountant opens the Currency & Exchange Rates view to see the client's functional currency (`VND`), supported foreign currencies (`USD`, `EUR`, `JPY`) with their decimal precision and FX accounts (`515` gain, `635` loss, `413` year-end revaluation), and record or inspect effective-dated exchange rates (`Ngày hiệu lực`, `Tỷ giá quy đổi`) per currency.

**Why this priority**: Eliminates manual rate look-ups when entering foreign-currency vouchers and ensures consistent FX rate history across the accounting team.

**Independent Test**: Record an exchange rate for `USD` on `2026-12-30` (`25,450`), query the latest rate for `USD` as of `2026-12-30`, and verify positive rate validation (`> 0`) and client isolation.

**Acceptance Scenarios**:

1. **Given** a client company using `VND` functional currency, **When** the user opens `Loại tiền & Tỷ giá`, **Then** the screen displays `VND`, `USD`, `EUR`, `JPY` with decimal precision, statutory FX accounts (`515`, `635`, `413`), and each currency's latest recorded rate.
2. **Given** the user records a new exchange rate (`USD`, `2026-12-30`, `25450`), **When** saved, **Then** it is stored using exact decimal arithmetic and immediately appears in the rate history list.
3. **Given** a zero or negative exchange rate (`<= 0`), **When** submitted, **Then** the system rejects it with a validation error.

---

### User Story 3 - View Read-Only Statutory Tax Rates Reference (`Biểu thuế GTGT / TNCN`) (Priority: P2)

An accountant opens the Tax Reference view to inspect immutable statutory VAT tiers (`KCT`, `0%`, `5%`, `8%`, `10%`) mapped to `01/GTGT` declaration indicators and tax accounts (`1331`, `33311`), alongside progressive Personal Income Tax (`TNCN`) brackets, without being able to alter or delete statutory tax codes.

**Why this priority**: Gives accountants an in-app statutory reference when classifying invoices and reviewing VAT returns, while protecting statutory tax integrity.

**Independent Test**: Open the Tax Reference view and verify all statutory VAT tiers (`KCT`, `0%`, `5%`, `8%`, `10%`) and PIT brackets render cleanly in read-only mode.

**Acceptance Scenarios**:

1. **Given** an accountant opens the `Biểu thuế GTGT & TNCN` view, **When** rendered, **Then** it displays the read-only VAT rate table (`KCT`, `0%`, `5%`, `8%`, `10%`) with `01/GTGT` indicator mappings and the progressive PIT bracket table.

---

### User Story 4 - Filter and Inspect Admin Tax Policy Timeline (`Chính sách Thuế & Tham số Pháp định`) (Priority: P2)

An `ADMIN` user opens `Cấu hình Hệ thống` → `Chính sách Thuế & Pháp định` and sees summary cards for currently active policy parameters (`Thuế GTGT giảm`, `Giảm trừ bản thân TNCN`, `Thuế suất TNDN`), can filter parameters by an `as_of` effective date (`Xem hiệu lực tại ngày`), and sees clear status badges (`Đang hiệu lực`, `Hết hiệu lực`, `Sắp áp dụng`) on each policy row.

**Why this priority**: Helps firm administrators quickly verify which statutory rates are active on any date before adding a new decree or resolution update.

**Independent Test**: Open the Admin Policy Parameters tab, enter an `as_of` date, and verify the summary cards, status badges, and filtered rows match the active rules on that date.

**Acceptance Scenarios**:

1. **Given** policy parameters exist with past, current, and future effective ranges, **When** the `ADMIN` views the tab, **Then** each row displays `Đang hiệu lực`, `Hết hiệu lực`, or `Sắp áp dụng` relative to the selected date.
2. **Given** the `ADMIN` changes the `Xem hiệu lực tại ngày` filter, **When** refreshed, **Then** the list and active summary cards reflect the parameters active on that date.

---

### Edge Cases

- **Client switching**: Switching client companies resets all UOM search/drawer state and exchange-rate filters with zero cross-client leakage.
- **Duplicate `(currency_code, effective_date)` rate**: Updating or re-entering a rate for the same currency and date either updates cleanly or prevents duplicate ambiguity deterministically.
- **API failure**: Any failed UOM, exchange-rate, or policy-parameter fetch displays an explicit error alert without falling back to sample data.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST allow updating an existing UOM's `name` and `is_active` status (`Ngừng sử dụng` / `Kích hoạt lại`) with atomic audit logging, and MUST never physically delete UOMs.
- **FR-002**: The system MUST store client-scoped exchange rates (`currency_code`, `effective_date`, `rate`) using exact decimal representation (`> 0`) and expose endpoints to list/upsert exchange rates.
- **FR-003**: The Currency & Exchange Rates UI MUST display `VND`, `USD`, `EUR`, `JPY` with decimal precision, `515`/`635`/`413` FX accounts, latest rate, and a form to record/update daily exchange rates using exact decimal input.
- **FR-004**: The Tax Reference UI MUST display immutable, read-only statutory VAT tiers (`KCT`, `0%`, `5%`, `8%`, `10%` with `01/GTGT` indicator mappings) and progressive PIT brackets.
- **FR-005**: The Admin Tax Policy tab MUST support `as_of` date filtering, display active summary cards, and show `Đang hiệu lực` / `Hết hiệu lực` / `Sắp áp dụng` status tags.
- **FR-006**: All monetary/rate validations MUST use exact decimal arithmetic (zero floating-point calculations) and display explicit error alerts on query failures.

### Key Entities

- **Unit of Measure (`Đơn vị tính`)**: Client-scoped measurement unit (`code`, `name`, `is_active`).
- **Exchange Rate Entry (`Tỷ giá quy đổi`)**: Client-scoped effective-dated FX rate (`currency_code`, `effective_date`, `rate > 0`).
- **Statutory Tax Reference (`Biểu thuế`)**: Immutable system-level VAT and PIT reference schedules.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can create, rename, and deactivate/reactivate a UOM in under 10 seconds without touching database tools.
- **SC-002**: Recording a daily exchange rate preserves exact decimal precision (`NUMERIC(18,6)`) and is immediately queryable per client.
- **SC-003**: Firm administrators can verify active VAT/PIT/CIT policy values as of any date in 1 click.

## Assumptions

- Functional currency remains `VND` per Circular 99/2025/TT-BTC; supported foreign currencies are `USD`, `EUR`, and `JPY`.
- `POST/GET /api/v1/firm/policy-params` (`ADMIN` only) is already implemented and will be reused as-is for US4.
