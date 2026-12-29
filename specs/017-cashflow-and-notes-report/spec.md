# Feature Specification: MISA AMIS Structured Cash Flow (`B 03-DN`) & Financial Notes (`B 09-DN`)

**Feature Branch**: `017-cashflow-and-notes-report`  
**Created**: 2026-12-29  
**Status**: Draft  
**Input**: User description: "/speckit-specify (B 03-DN & B 09-DN MISA AMIS wireframe design)"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Structured Cash Flow Statement (`B 03-DN` / `B03-DNN`) (Priority: P1)

As an Accountant, I want to view the Cash Flow Statement (`B 03-DN` under Circular 99/2025/TT-BTC or `B03-DNN` under Circular 133/2016/TT-BTC) in a structured MISA AMIS layout with Operating (`I. HĐKD`), Investing (`II. HĐĐT`), and Financing (`III. HĐTC`) sections, bold subtotal/summary lines (`20`, `30`, `40`, `50`, `60`, `70`), cash reconciliation status, `Thuyết minh` links, and balance drill-down so that I can verify period cash movements at a glance.

**Why this priority**: A flat 3-column list without hierarchy, zero-row filtering, negative-parentheses formatting, or drill-down makes `B 03-DN` inconsistent with `B 01-DN` and `B 02-DN`.

**Independent Test**: Open the Cash Flow tab (`B 03-DN` / `B03-DNN`) for a client with cash/bank activity, verify the reconciliation status banner (`70 == 111*+112*`), hierarchical sections with bold totals (`20`, `30`, `40`, `50`, `60`, `70`), parentheses for outflows, `hideZeroRows` filtering, `V.01` jump to Notes, and click-to-drill-down Drawer.

**Acceptance Scenarios**:

1. **Given** a client with cash/bank receipts and payments, **When** an accountant opens the Cash Flow tab, **Then** the screen displays the regime-appropriate form code (`B 03-DN` or `B03-DNN`), a cash reconciliation alert (`is_reconciled`), and all cash flow lines formatted with exact decimal arithmetic and accounting parentheses `(x.xxx.xxx)` for outflows.
2. **Given** "Ẩn chỉ tiêu có số dư = 0" is enabled in `Tham số`, **When** viewing the Cash Flow tab, **Then** zero-only detail lines are hidden while section/summary totals (`20`, `30`, `40`, `50`, `60`, `70`) remain visible.
3. **Given** a Cash Flow line with `V.01` `Thuyết minh` reference (`60`, `70`) or any cash flow figure, **When** clicked, **Then** `V.01` switches to the Financial Notes tab and clicking an amount opens the detail drill-down drawer with General Ledger navigation.

---

### User Story 2 - Structured Multi-Section Financial Statement Notes (`B 09-DN` / `B09-DNN`) (Priority: P2)

As a Chief Accountant, I want the Financial Statement Notes (`B 09-DN` / `B09-DNN`) to display structured statutory sections — Company & Accounting Regime Profile (`Phần I & II`), Cash (`V.01`), Inventory (`V.04`), Fixed Assets (`V.08`), Taxes (`V.17`), Equity (`V.25`), and P&L Breakdown (`Phần VI`) — with quick-jump section navigation and expand/collapse controls so that every note referenced from `B 01-DN`, `B 02-DN`, and `B 03-DN` is inspectable in one place.

**Why this priority**: Currently `inventory_summary` (`V.04`), `company` (`Phần I & II`), and `pnl_breakdown` (`Phần VI`) returned by the backend are hidden in the UI, breaking cross-references from `B 01-DN` and `B 02-DN`.

**Independent Test**: Open the Financial Notes tab (`B 09-DN` / `B09-DNN`), verify Company & Regime metadata renders in `Phần I & II`, all sub-tables (`V.01` Cash, `V.04` Inventory SKUs/quantities/values, `V.08` Fixed Assets, `V.17` Taxes, `V.25` Equity) and `Phần VI` P&L Breakdown render cleanly, and expand/collapse + quick-jump controls work.

**Acceptance Scenarios**:

1. **Given** a client with cash, inventory, fixed assets, taxes, equity, and P&L data, **When** an accountant opens `B 09-DN` / `B09-DNN`, **Then** `Phần I & II` displays legal name, MST, regime, fiscal year start month, and currency; `Phần V` displays `V.01`, `V.04`, `V.08`, `V.17`, and `V.25` tables; and `Phần VI` displays the P&L summary.
2. **Given** a client with zero inventory items or empty sub-sections, **When** viewing `B 09-DN`, **Then** empty sections display clean empty-state messages without crashing or falling back to sample data.

---

### User Story 3 - Regime Alignment & Error Resilience (Priority: P3)

As an Accountant, I want `B 03-DN`/`B 09-DN` tab labels and headers to adapt to `TT99_2025` vs `TT133_2016` and display explicit error alerts on query failure so that SME and general enterprise filings stay accurate and failures are never masked.

**Why this priority**: Ensures regime consistency across all 4 tabs (`B 01`, `B 02`, `B 03`, `B 09`) and maintains production error transparency.

**Independent Test**: Switch between `TT99_2025` and `TT133_2016` clients and verify tab/header form codes (`B 03-DN`/`B 09-DN` vs `B03-DNN`/`B09-DNN`) update dynamically; simulate API failure and confirm error alerts render without sample fallback.

**Acceptance Scenarios**:

1. **Given** an active `TT133_2016` client, **When** viewing Financial Statements, **Then** Cash Flow and Financial Notes tabs/headers display `B03-DNN` and `B09-DNN`.
2. **Given** a failed Cash Flow or Financial Notes request, **When** the tab renders, **Then** an error alert displays the failure reason without fallback data.

---

### Edge Cases

- What happens when `B 03-DN` `is_reconciled` is `false`? A red error/warning banner MUST alert the accountant that closing cash (`70`) does not reconcile with `111* + 112*`.
- What happens when switching clients or periods? All queries and drill-down drawers MUST reset cleanly so prior client/period notes never bleed across.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST render `B 03-DN` / `B03-DNN` with Cash Reconciliation banner, structured sections (`I. HĐKD`, `II. HĐĐT`, `III. HĐTC`, summary `50`–`70`), bold total lines (`20`, `30`, `40`, `50`, `60`, `70`), negative parentheses formatting, and `hideZeroRows` support.
- **FR-002**: System MUST support `V.01` `Thuyết minh` jump from `B 03-DN` (`60`, `70`) to Financial Notes and clickable cash flow amount drill-down into the detail drawer with General Ledger navigation.
- **FR-003**: System MUST render `B 09-DN` / `B09-DNN` with structured collapsible sections for `Phần I & II` (company & accounting policy), `V.01` (cash), `V.04` (inventory summary with SKU, name, qty, value), `V.08` (fixed assets), `V.17` (taxes), `V.25` (equity), and `Phần VI` (P&L breakdown), plus quick-jump links and expand/collapse-all toggle.
- **FR-004**: System MUST display regime-appropriate form codes (`B 03-DN`/`B 09-DN` for `TT99_2025`; `B03-DNN`/`B09-DNN` for `TT133_2016`) and explicit error alerts on query failure without silent sample fallbacks.

### Key Entities *(include if feature involves data)*

- **Cash Flow Statutory Line**: Line code (`01`–`70`), Vietnamese label, hierarchy/total flag, `Thuyết minh` reference, and exact decimal amount.
- **Financial Notes Section**: Grouped statutory disclosure (`I & II`, `V.01`, `V.04`, `V.08`, `V.17`, `V.25`, `VI`) bound to `as_of` and `period_code`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants see 100% of `CashFlowStatementDto` (`01`–`70`) and `FinancialNotesDto` (`company`, `cash_breakdown`, `inventory_summary`, `fixed_assets`, `taxes`, `equity`, `pnl_breakdown`) fields in structured MISA AMIS layouts.
- **SC-002**: All automated Vitest behavioral tests (covering `B 03-DN` sections/reconciliation/zero-filter, `B 09-DN` all sections including `V.04` inventory & `VI` P&L, `TT133_2016` labels, and error states) and production build pass with zero errors.

## Assumptions

- Backend `GET /api/v1/reports/cash-flow` and `GET /api/v1/reports/financial-notes` already return all required fields (`CashFlowStatementDto` and `FinancialNotesDto`).
