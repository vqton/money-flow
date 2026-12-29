# Feature Specification: Full Statutory Income Statement (MISA AMIS Standard)

**Feature Branch**: `016-income-statement-report`  
**Created**: 2026-12-29  
**Status**: Draft  
**Input**: User description: "/speckit-specify (Income Statement B 02-DN / B02-DNN — MISA AMIS latest version wireframe)"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Statutory 5-Column Comparative Income Statement (Priority: P1)

As an Accountant, I want to view the complete statutory Income Statement (`B 02-DN` under Circular 99/2025/TT-BTC or `B02-DNN` under Circular 133/2016/TT-BTC) with all statutory lines (`01` through `60`), `Thuyết minh` references, current-period figures (`Kỳ này`), and prior-period comparative figures (`Kỳ trước`) so that I can analyze revenue, deductions, cost of goods sold, financial/operating/other results, CIT, and net profit after tax.

**Why this priority**: Showing only 5 summary rows hides sales deductions (`521`), financial income/expenses (`515`/`635`), selling vs. administrative split (`641`/`642`), other income/expenses (`711`/`811`), CIT (`8211`), and prior-period comparisons required for statutory filings and management review.

**Independent Test**: Open the Income Statement tab (`B 02-DN` or `B02-DNN`) for a client with posted revenue, deductions, expenses, and prior-period data, and verify all statutory lines (`01`–`60`) render across 5 columns (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Kỳ này`, `Kỳ trước`) with bold subtotal/profit lines (`10`, `20`, `30`, `40`, `50`, `60`) and exact decimal formatting.

**Acceptance Scenarios**:

1. **Given** a client with posted revenue, sales deductions, COGS, operating expenses, financial items, other items, and CIT, **When** an accountant opens the Income Statement tab, **Then** the report displays the regime-appropriate form code (`B 02-DN` for `TT99_2025` or `B02-DNN` for `TT133_2016`) and renders lines `01`, `02`, `10`, `11`, `20`, `21`, `22`, `25`, `26`, `30`, `31`, `32`, `40`, `50`, `51`, `60` with `Kỳ này` and `Kỳ trước` comparative columns.
2. **Given** a loss or negative profit line (such as negative gross profit or net loss), **When** negative-in-parentheses formatting is enabled, **Then** negative values render in parentheses `(x.xxx.xxx)` using exact decimal arithmetic without floating-point drift.
3. **Given** an Income Statement request with no prior-period data, **When** the report loads, **Then** `Kỳ trước` renders `0` cleanly without crashing.

---

### User Story 2 - Zero-Row Filtering & Refresh Consistency (Priority: P2)

As an Accountant, I want the `Tham số` display preferences (hide zero-balance lines, negative-parentheses formatting) and `Nạp lại` refresh button to apply consistently to the Income Statement as well as the Statement of Financial Position so that I can inspect clean reports without unused zero lines.

**Why this priority**: Consistent report parameter controls across `B 01-DN` and `B 02-DN` eliminate redundant configuration steps and keep financial statement workflows uniform.

**Independent Test**: Enable "Ẩn chỉ tiêu có số dư = 0" in `Tham số`, switch to the Income Statement tab, and verify zero-only detail lines (e.g., `02`, `31`, `32` when both current and prior periods are zero) are hidden while key profit/total lines (`10`, `20`, `30`, `50`, `60`) remain visible; click `Nạp lại` and confirm fresh data is fetched.

**Acceptance Scenarios**:

1. **Given** an Income Statement where some detail lines have zero amounts in both `Kỳ này` and `Kỳ trước`, **When** "Ẩn chỉ tiêu có số dư = 0" is active, **Then** those zero-only detail lines are hidden while key summary/profit lines (`10`, `20`, `30`, `50`, `60`) remain visible.
2. **Given** newly posted P&L vouchers, **When** the accountant clicks `Nạp lại`, **Then** the Income Statement re-fetches live figures from the server.

---

### User Story 3 - Note Cross-Reference & Account Drill-Down (Priority: P3)

As a Chief Accountant, I want to click a line's `Thuyết minh` reference (`VI.01`, `VI.03`, etc.) to jump to Financial Notes (`B 09-DN`) and click a `Kỳ này` amount to inspect constituent P&L accounts and navigate to the General Ledger so that I can verify profit and expense drivers immediately.

**Why this priority**: Rapid drill-down from `B 02-DN` lines (`01`, `11`, `25`, `26`, `51`) to underlying GL accounts (`511`, `632`, `641`, `642`, `8211`) speeds up month-end P&L review.

**Independent Test**: Click `VI.01` on Line `01` to jump to the `B 09-DN` tab, and click the `Kỳ này` figure on Line `11` (`Giá vốn hàng bán`) to open a detail drawer displaying constituent account hint (`632`), current/prior amounts, and a shortcut to the General Ledger.

**Acceptance Scenarios**:

1. **Given** an Income Statement line with a `Thuyết minh` reference (`VI.01`, `VI.03`, etc.), **When** the accountant clicks the reference badge, **Then** the view switches to the Financial Notes (`B 09-DN`) tab.
2. **Given** an Income Statement line, **When** the accountant clicks its `Kỳ này` amount, **Then** a detail drawer opens displaying line code, title, constituent account hint, `Kỳ này` / `Kỳ trước` amounts, and a General Ledger navigation action.

---

### Edge Cases

- What happens when calculating derived lines `40` (`Lợi nhuận khác = 31 - 32`) and `50` (`Tổng lợi nhuận kế toán trước thuế = 30 + 40`) in the UI? Derived sums/differences MUST use exact scaled integer (`BigInt`) arithmetic rather than JavaScript floating-point numbers.
- What happens when switching the active client (`TT99_2025` ↔ `TT133_2016`) or active accounting period? All report data and open drill-down drawers MUST reset cleanly so stale figures from another client or period never appear.
- What happens when the Income Statement API fails? A clear error alert MUST display without silent fallback to sample arrays.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST render the full statutory Income Statement lines (`01`, `02`, `10`, `11`, `20`, `21`, `22`, `25`, `26`, `30`, `31`, `32`, `40`, `50`, `51`, `60`) across 5 columns (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Kỳ này`, `Kỳ trước`) using regime-appropriate form codes (`B 02-DN` / `B02-DNN`).
- **FR-002**: System MUST compute any derived statutory subtotals (`40 = 31 - 32`, `50 = 30 + 40`) using exact decimal arithmetic (zero floating-point) and format negative amounts with optional accounting parentheses.
- **FR-003**: System MUST apply `Tham số` preferences (`hideZeroRows`, `negativeInParens`) and `Nạp lại` refresh to the Income Statement while keeping key profit/total lines (`10`, `20`, `30`, `50`, `60`) visible when zero-hiding is active.
- **FR-004**: System MUST support clickable `Thuyết minh` jumps to `B 09-DN` and clickable `Kỳ này` drill-down drawers showing constituent accounts (`511`, `521`, `632`, `515`, `635`, `641`, `642`, `711`, `811`, `821`) and General Ledger navigation.
- **FR-005**: System MUST display explicit error alerts on query failure and never fall back to hardcoded sample data.

### Key Entities *(include if feature involves data)*

- **Income Statement Statutory Line**: Line code (`01`–`60`), Vietnamese statutory label, `Thuyết minh` reference, current-period decimal amount, prior-period decimal amount, and constituent account hint.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants see all 16 statutory `B 02-DN` / `B02-DNN` lines (`01`–`60`) with `Kỳ này` and `Kỳ trước` comparative figures and zero floating-point drift.
- **SC-002**: Zero-row filtering and `Thuyết minh` / drill-down interactions work seamlessly across both `TT99_2025` and `TT133_2016` clients.
- **SC-003**: All automated Vitest behavioral tests (`renderToStaticMarkup` covering 5-column lines, `prior_period`, negative parentheses, `TT133_2016`, loading, empty, and error states) and production build pass with zero errors.

## Assumptions

- The existing `GET /api/v1/reports/income-statement` endpoint already returns `regime_code`, `form_code`, `period_code`, `gross_revenue`, `revenue_deductions`, `revenue`, `cogs`, `gross_profit`, `financial_income`, `financial_expenses`, `selling_expenses`, `admin_expenses`, `operating_expenses`, `operating_profit`, `other_income`, `other_expenses`, `cit_expense`, `net_profit`, and `prior_period`.
