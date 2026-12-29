# Feature Specification: Header Regime Badge, Responsive Toolbar Layout, and Demo Seed Recovery

**Feature Branch**: `013-ui-header-regime-and-demo-seed`  
**Created**: 2026-12-29  
**Status**: Draft  
**Input**: User description: "/speckit-specify Fix header/regime badge + re-seed 0109998888"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Dynamic Header Regime Badge & Non-Overlapping Header Bar (Priority: P1)

As an Accountant switching between `TT99_2025` and `TT133_2016` client companies, I want the application header badge to accurately display the active client's accounting regime and keep all header controls readable without overlapping `Đăng xuất` at narrow desktop widths (`~880px`–`1280px`).

**Why this priority**: Displaying `TT99/2025` in the top bar while viewing a `TT133_2016` company misleads accountants about which statutory chart of accounts and reporting regime is active, and overlapping buttons block logout/period visibility.

**Independent Test**: Switch between a `TT99_2025` client and a `TT133_2016` client at `1280x800` (and narrow pane widths) and verify the header badge switches between `TT99/2025` and `TT133/2016` with zero text overlap on `Đăng xuất`, period status, or user name.

**Acceptance Scenarios**:

1. **Given** an active client configured with `TT133_2016`, **When** any workspace page loads, **Then** the top header badge displays `TT133/2016` (and `TT99/2025` when switched back to a `TT99_2025` client).
2. **Given** a `1280x800` viewport or narrow side-pane width (`~880px`), **When** the top header renders client name, period status, regime badge, user label, and logout button, **Then** no element overlaps or clips `Đăng xuất` or adjacent controls.

---

### User Story 2 - Clean Narrow-Width Action Bars & Table Row Keys (Priority: P2)

As an Accountant using `/reports`, `/purchases`, and `/general-ledger`, I want action toolbars to wrap cleanly without horizontal page overflow and ledger tables to render without console deprecation warnings.

**Why this priority**: Horizontal overflow on `/reports` and clipped headings on `/purchases` degrade daily usability at standard laptop/split-pane widths.

**Independent Test**: Open `/reports`, `/purchases`, and `/general-ledger` at `1280x800` / narrow pane width and verify zero horizontal overflow, clean heading/button wrapping, and zero deprecated `rowKey` index warnings.

**Acceptance Scenarios**:

1. **Given** the `/reports` and `/purchases` views at narrow desktop width, **When** toolbars render action buttons alongside titles, **Then** controls wrap cleanly within the container without horizontal overflow or overlapping headings.
2. **Given** the `/general-ledger` table with posted entries, **When** rows render, **Then** each row uses a deterministic unique key without triggering table `rowKey` index deprecation warnings.

---

### User Story 3 - Healthy Demo Company `0109998888` Data Verification (Priority: P3)

As an Operator/QA reviewer, I want the primary demo company `0109998888` freshly seeded and verified in the live web application so that all main accounting screens display realistic Vietnamese SME data without server errors.

**Why this priority**: Live browser verification showed `0109998888` returning HTTP 500 because its client database was missing while still marked active in the control registry.

**Independent Test**: Re-seed `0109998888` via the local demo seeder, log into the live app, select `0109998888`, and verify Dashboard, `/general-ledger`, `/purchases`, `/audit`, `/payroll`, and `/reports` all load with HTTP 200 and populated data.

**Acceptance Scenarios**:

1. **Given** a local development database environment, **When** the demo company seeder runs for `0109998888`, **Then** `0109998888` is provisioned, active, and populated with realistic 2026 accounting data.
2. **Given** `0109998888` selected in the live browser, **When** navigating across Dashboard, General Ledger, Purchases, Audit, Payroll, and Reports, **Then** every page loads with zero HTTP 500 errors and displays live demo figures.

---

### Edge Cases

- What happens when no active client is selected yet (or before company profile loads)? The header MUST gracefully omit or show a neutral regime state without crashing or flashing the wrong regime.
- What happens when a client name is very long in the header? The client selector/title MUST truncate with ellipsis without pushing `Đăng xuất` off-screen or overlapping controls.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Top workspace header MUST derive and display the active client's accounting regime (`TT99/2025` for `TT99_2025`, `TT133/2016` for `TT133_2016`) from the active client's profile/context rather than a hardcoded string.
- **FR-002**: Top workspace header layout MUST wrap or flex cleanly at narrow desktop widths (`>= 850px`) so `Đăng xuất`, user role, period status, and regime badge never overlap.
- **FR-003**: `/reports` and `/purchases` card/page headers MUST allow action buttons to wrap cleanly so no horizontal overflow or title clipping occurs.
- **FR-004**: `/general-ledger` table MUST use deterministic unique row keys without relying on the deprecated `rowKey` index parameter.
- **FR-005**: Demo company `0109998888` MUST be freshly seeded and verified end-to-end in the live browser with zero HTTP 500 errors.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Switching between `TT133_2016` and `TT99_2025` clients updates the header regime badge 100% accurately (`TT133/2016` vs `TT99/2025`).
- **SC-002**: Zero overlapping controls in the top header and zero horizontal overflow on `/reports` and `/purchases` at `1280x800` and `~880px` pane widths.
- **SC-003**: All main pages on demo company `0109998888` load with HTTP 200 and live data in the live browser verification.

## Assumptions

- **A-001**: Active client regime is already returned by the company profile / client list endpoints; no backend schema migration is required.
- **A-002**: Only local demo company `0109998888` is re-seeded; unrelated stale test databases in local dev do not block this feature.
