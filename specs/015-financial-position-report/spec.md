# Feature Specification: Full Statutory Statement of Financial Position (MISA AMIS Standard)

**Feature Branch**: `015-financial-position-report`  
**Created**: 2026-12-29  
**Status**: Draft  
**Input**: User description: "/speckit-specify (Báo cáo tình hình tài chính — MISA AMIS latest version design & wireframe)"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Statutory 5-Column Statement of Financial Position (Priority: P1)

As an Accountant, I want to view the complete statutory Statement of Financial Position (`B 01-DN` under Circular 99/2025/TT-BTC or `B01a-DNN` under Circular 133/2016/TT-BTC) with hierarchical sections, line codes (`100`–`440`), closing balances (`Số cuối năm`), and fiscal-year opening balances (`Số đầu năm`) so that I can review the company's full asset, liability, and equity structure at a glance.

**Why this priority**: A 3-row summary is insufficient for statutory review and audit; accountants need every statutory line item with side-by-side opening and closing comparative balances and an explicit Assets = Liabilities + Equity check.

**Independent Test**: Open the Financial Statements workspace for a client with posted balances, view the Statement of Financial Position tab, and verify all statutory lines render with `Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Số cuối năm`, and `Số đầu năm` columns, bold section totals (`100`, `200`, `270`, `300`, `400`, `440`), and an equilibrium status banner.

**Acceptance Scenarios**:

1. **Given** a client with posted opening and period balances, **When** an accountant opens the Statement of Financial Position, **Then** the report displays the company name, Tax Code, statutory form code (`B 01-DN` or `B01a-DNN`), cut-off date, and all statutory lines with comparative `Số cuối năm` and `Số đầu năm` decimal-formatted amounts.
2. **Given** contra-asset or negative-balance lines (such as accumulated depreciation `223` or losses), **When** negative-parentheses display is active, **Then** negative amounts render in parentheses `(x.xxx.xxx)` while maintaining exact decimal values.
3. **Given** an unbalanced ledger state (`Total Assets != Total Liabilities + Equity`), **When** the report loads, **Then** a clear error banner alerts the accountant with the exact imbalance and disables HTKK BCTC XML export.

---

### User Story 2 - Report Parameters, Zero-Row Filtering & Reload (Priority: P2)

As an Accountant, I want to configure report parameters (cut-off date, hide zero-balance lines, negative-parentheses formatting) and reload the report on demand so that I can inspect clean, focused statements after posting or adjusting vouchers.

**Why this priority**: Statutory templates contain dozens of lines that are zero for many SMEs; toggling zero-balance lines and refreshing after adjustments are core daily workflows.

**Independent Test**: Open the report parameter dialog, toggle "Hide zero-balance lines", apply parameters, and verify lines where both opening and closing amounts equal zero are hidden while section totals remain visible; click Reload and confirm fresh balances are fetched.

**Acceptance Scenarios**:

1. **Given** a Statement of Financial Position with several zero-balance lines, **When** the accountant enables "Ẩn chỉ tiêu có số dư = 0", **Then** zero-balance detail lines are hidden while main section totals (`100`, `200`, `270`, `300`, `400`, `440`) remain visible.
2. **Given** newly posted vouchers in another tab or window, **When** the accountant clicks "Nạp lại", **Then** the report re-fetches live balances from the server without reloading the entire application.

---

### User Story 3 - Note Cross-Reference & Account Drill-Down (Priority: P3)

As a Chief Accountant, I want to click a line's `Thuyết minh` reference to jump to the corresponding Financial Notes section and click a balance figure to inspect its underlying account breakdown so that I can verify statutory figures without manually hunting through ledgers.

**Why this priority**: Traceability from financial statement line items (`110`, `131`, `140`, `311`, `313`) down to General Ledger accounts is essential for month-end and year-end audit review.

**Independent Test**: Click a line's `Thuyết minh` badge (`V.01`, `V.03`, etc.) to switch to the Financial Notes tab, and click a closing balance figure on a receivable/cash/inventory line to open a detail drawer showing the constituent accounts and a link to the General Ledger.

**Acceptance Scenarios**:

1. **Given** a Statement of Financial Position line with a `Thuyết minh` reference, **When** the accountant clicks the reference badge, **Then** the view switches to the Financial Notes (`B 09-DN`) tab.
2. **Given** a detail line with a non-zero closing balance, **When** the accountant clicks the balance cell, **Then** a detail drawer opens showing the line code, line title, opening and closing amounts, and a shortcut to inspect the General Ledger.

---

### User Story 4 - Statutory Print & Export Actions (Priority: P4)

As an Accountant, I want a unified Export menu (Excel data/print formats and HTKK BCTC XML) and a clean Print view so that I can submit statutory filings and share formatted statements with management.

**Why this priority**: Accountants export both raw data for internal review and formatted/XML files for management sign-off and tax portal submission.

**Independent Test**: Trigger the Export dropdown to download Excel and HTKK BCTC XML (when balanced) and trigger Print preview to confirm clean statutory layout.

**Acceptance Scenarios**:

1. **Given** a balanced Statement of Financial Position, **When** the accountant selects Excel export or HTKK BCTC XML export, **Then** the corresponding file downloads cleanly with clear success feedback.
2. **Given** a failed report or export request, **When** an error occurs, **Then** a visible error alert or message reports the failure without falling back to sample data.

---

### Edge Cases

- What happens when switching the active client company (`TT99_2025` ↔ `TT133_2016`) while viewing the Statement of Financial Position? All report data, parameter overrides, and open drill-down drawers MUST reset so data from the previous client never bleeds across.
- What happens when both `opening_amount` and `closing_amount` are `"0"` or `"0.0000"`? Zero-detection MUST compare normalized decimal strings without floating-point conversion.
- What happens when a period has no opening balances (`Số đầu năm = 0`)? The column MUST display `0` cleanly without errors.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST render the full statutory Statement of Financial Position lines returned by the backend (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Số cuối năm`, `Số đầu năm`) with visual hierarchy (bolding section headers and totals `100`, `200`, `270`, `300`, `400`, `440`, indenting child lines) and company/regime header metadata.
- **FR-002**: System MUST format all monetary amounts from exact decimal strings using Vietnamese thousand separators, supporting optional negative-in-parentheses formatting `(x.xxx.xxx)`.
- **FR-003**: System MUST display an Assets = Liabilities + Equity (`270 == 440`) equilibrium status banner and block HTKK BCTC XML export when unbalanced.
- **FR-004**: System MUST provide a Report Parameters modal (`Tham số`) allowing cut-off date override, hide-zero-lines toggle, and negative-parentheses toggle, plus a `Nạp lại` refresh action.
- **FR-005**: System MUST support clicking `Thuyết minh` references to switch to the Financial Notes tab and clicking balance cells to open a line detail drill-down drawer with General Ledger navigation.
- **FR-006**: System MUST provide Print (`In`) and unified Export (`Xuất khẩu`: Excel & HTKK BCTC XML) actions with explicit error feedback on failure and no silent sample fallbacks.

### Key Entities *(include if feature involves data)*

- **Statement of Financial Position Line**: Statutory line item (`code`, `name_vi`, `opening_amount`, `closing_amount`, optional `note_ref`, hierarchy level).
- **Report Display Parameters**: User-selected cut-off date, zero-row visibility flag, and negative-number formatting preference.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants see 100% of backend-returned statutory `B 01-DN` / `B01a-DNN` lines with both `Số cuối năm` and `Số đầu năm` columns and zero floating-point formatting drift.
- **SC-002**: Toggling zero-row hiding filters out zero-only detail lines while keeping 100% of section totals visible.
- **SC-003**: Clicking `Thuyết minh` or a line balance provides immediate navigation/drill-down without page reload.
- **SC-004**: Automated behavioral tests (covering loading, balanced, unbalanced, empty, error, zero-filter, and `TT133_2016` vs `TT99_2025` states) and production build pass with zero errors.

## Assumptions

- The existing backend `GET /api/v1/reports/balance-sheet` endpoint already returns `regime_code`, `form_code`, `as_of`, `fiscal_year_start`, `total_assets`, `total_liabilities`, `total_equity`, `is_balanced`, and `lines` (`code`, `name_vi`, `opening_amount`, `closing_amount`).
- `Thuyết minh` codes (`V.01`, `V.03`, etc.) and hierarchy levels can be derived cleanly in the presentation layer from statutory line codes (`100`–`440`).
