# Feature Specification: Circular 133/2016 `B02-DNN` Line 24 & `F01-DNN` Trial Balance Alignment

**Feature Branch**: `018-tt133-b02-and-f01-alignment`  
**Created**: 2026-12-29  
**Status**: Draft  
**Input**: User description: "/speckit-specify (Circular 133/2016 B02-DNN Line 24 & F01-DNN Trial Balance alignment)"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Circular 133/2016 `B02-DNN` Line 24 (`Chi phí quản lý kinh doanh`) (Priority: P1)

As an SME Accountant using Circular 133/2016/TT-BTC, I want the Income Statement (`B02-DNN`) to combine operating expenses into Line `24` (`Chi phí quản lý kinh doanh` — account `642`) instead of displaying Circular 99/2025 lines `25` (`Chi phí bán hàng`) and `26` (`Chi phí quản lý doanh nghiệp`) so that the SME filing matches statutory form `B02-DNN` without non-existent account references.

**Why this priority**: Circular 133/2016 does not have account `641` or separate lines `25`/`26`; displaying `25`/`26` on `B02-DNN` misleads SME accountants and diverges from HTKK `B02-DNN`.

**Independent Test**: Render or view the Income Statement for a `TT133_2016` client and verify Line `24` (`Chi phí quản lý kinh doanh`) appears with combined operating expenses while `25` and `26` are omitted; verify a `TT99_2025` client continues showing `25` and `26`.

**Acceptance Scenarios**:

1. **Given** an active client configured with `TT133_2016`, **When** viewing the Income Statement (`B02-DNN`), **Then** Line `24` (`Chi phí quản lý kinh doanh`, account `642`) renders with combined operating expenses (`Kỳ này` and `Kỳ trước`), and lines `25`/`26` are not shown.
2. **Given** an active client configured with `TT99_2025`, **When** viewing the Income Statement (`B 02-DN`), **Then** lines `25` (`Chi phí bán hàng`) and `26` (`Chi phí quản lý doanh nghiệp`) continue rendering normally.

---

### User Story 2 - Statutory `F01-DNN` Trial Balance Alignment & Totals (Priority: P2)

As an SME Accountant, I want the Trial Balance screen to display its statutory form badge (`F01-DNN` for `TT133_2016`), allow hiding zero-balance accounts, and compute exact `Tổng cộng` Debit and Credit totals with an equilibrium check so that I can verify and attach `F01-DNN` to the annual Tax Department filing.

**Why this priority**: `F01-DNN` is mandatory for `TT133_2016` Tax Department submissions; accountants need exact Debit/Credit totals, zero-row filtering, and Excel export in one screen.

**Independent Test**: Open Trial Balance for a `TT133_2016` client with balanced Debit/Credit rows, verify the `F01-DNN` (`TT133/2016`) badge, `Tổng cộng` row showing equal total Debit and total Credit using exact decimal arithmetic, zero-row toggle, and Excel export.

**Acceptance Scenarios**:

1. **Given** an active `TT133_2016` client, **When** an accountant opens Trial Balance, **Then** the header displays `F01-DNN` (`TT133/2016`), and the table footer displays exact `Tổng cộng` Debit and Credit totals plus an equilibrium status tag.
2. **Given** accounts with zero Debit and zero Credit, **When** the accountant enables "Ẩn TK = 0", **Then** zero-only rows are hidden while non-zero accounts and `Tổng cộng` remain unchanged.

---

### Edge Cases

- What happens when Trial Balance totals are computed in the browser? Totals MUST use exact scaled `BigInt` decimal addition (never floating-point `Number`) and zero-checks MUST use string-based decimal inspection.
- What happens when `B02-DNN` is exported or filtered with `hideZeroRows`? Line `24` MUST remain visible whenever operating expenses are non-zero in either `Kỳ này` or `Kỳ trước`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST render Line `24` (`Chi phí quản lý kinh doanh`, `642`) instead of lines `25`/`26` on the Income Statement when the active regime is `TT133_2016` (`B02-DNN`), while preserving `25`/`26` for `TT99_2025` (`B 02-DN`).
- **FR-002**: System MUST display the statutory form badge (`F01-DNN` for `TT133_2016`, `CĐTK` / `TT99/2025` for `TT99_2025`) on the Trial Balance screen.
- **FR-003**: System MUST compute and display exact `Tổng cộng` Debit and Credit totals and equilibrium status on the Trial Balance using zero-float decimal arithmetic, plus an "Ẩn TK = 0" filter toggle and `Nạp lại` refresh.
- **FR-004**: System MUST display explicit error alerts on query failure without silent fallback data.

### Key Entities *(include if feature involves data)*

- **B02-DNN Line 24**: Combined SME operating expense line (`Chi phí quản lý kinh doanh`, account `642`).
- **Trial Balance Summary**: Exact decimal `total_debit`, `total_credit`, and `is_balanced` totals across posted accounts.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `B02-DNN` (`TT133_2016`) renders Line `24` (`642`) with exact `Kỳ này` / `Kỳ trước` figures and zero floating-point drift.
- **SC-002**: `F01-DNN` Trial Balance displays exact `Tổng cộng` Debit = Credit totals and `F01-DNN` badge for `TT133_2016`.
- **SC-003**: All automated Vitest tests and production build pass with zero errors.

## Assumptions

- `TrialBalance` rows from `GET /api/v1/accounting/trial-balance` already return exact decimal strings for `total_debit` and `total_credit`.
- Active client `regime_code` is available from `setupApi.getConfig` (`WorkspacePage`) and `IncomeStatementDto.regime_code`.
