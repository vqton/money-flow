# Feature Specification: Fixed Assets Hub Upgrade (MISA AMIS & Statutory S21-DN UX)

**Feature Branch**: `035-fa-hub-upgrade`  
**Created**: 2026-12-31  
**Status**: Draft  
**Input**: User description: "Upgrade Fixed Assets (FA / TSCĐ) workspace based on MISA AMIS and Fast Business fit analysis: KPI strip + Asset Card detail drawer + editable non-financial metadata, opening accumulated depreciation support, per-asset monthly depreciation breakdown table, disposal history tab, and statutory Fixed Asset Register (Mẫu S21-DN)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fixed Asset Overview KPIs, Search, and Asset Card Detail (`Thẻ TSCĐ`) (Priority: P1)

As an accountant managing fixed assets for an SME client, I want to see a summary KPI strip (Total Original Cost, Accumulated Depreciation, Remaining Net Book Value, Active Asset Count), search/filter assets by status, and click any asset to inspect its Asset Card (`Thẻ TSCĐ`) with period-by-period depreciation history and edit safe metadata (Asset Name, Expense Account, Active status).

**Why this priority**: Accountants need immediate visibility into portfolio totals and individual asset depreciation progress without scanning raw general ledger vouchers.

**Independent Test**: Can be tested independently by loading the Fixed Assets workspace with active and disposed assets, verifying KPI totals match the asset list, filtering by status/keyword, opening an Asset Card drawer, and updating an asset's name or expense account.

**Acceptance Scenarios**:

1. **Given** an active client with registered fixed assets, **When** the accountant opens the Fixed Assets workspace, **Then** the KPI strip displays accurate totals for Original Cost, Accumulated Depreciation, Remaining Net Book Value, and Active Asset count.
2. **Given** the Fixed Assets list, **When** the accountant types a code/name in search or selects a status filter (`Đang sử dụng`, `Đã khấu hao hết`, `Đã ghi giảm / Ngừng dùng`), **Then** the table updates to show only matching assets.
3. **Given** an existing fixed asset, **When** the accountant opens its Asset Card (`Thẻ TSCĐ`), **Then** the drawer shows full asset details, depreciation progress, and historical monthly depreciation entries, and allows updating the asset's name, expense account, or active status (blocked if already disposed or if historical cost fields are protected).

---

### User Story 2 - Opening Accumulated Depreciation (`Khai báo TSCĐ đầu kỳ`) (Priority: P1)

As an accountant onboarding an existing SME mid-lifecycle, I want to enter prior accumulated depreciation (`Đã khấu hao lũy kế đầu kỳ`) when registering a fixed asset so the system accurately tracks remaining net book value and stops depreciating once original cost is fully recovered.

**Why this priority**: SMEs migrating from spreadsheets or other accounting software almost always have partially depreciated assets; without opening accumulated depreciation, asset balances and future depreciation schedules are overstated.

**Independent Test**: Can be tested independently by registering a fixed asset with `Original Cost = 120,000,000` and `Opening Accumulated Depreciation = 40,000,000`, verifying Remaining NBV is `80,000,000`, and confirming invalid values (`< 0` or `> Original Cost`) are rejected.

**Acceptance Scenarios**:

1. **Given** the Fixed Asset registration form, **When** the accountant enters `Original Cost = 120,000,000`, `Useful Life = 24 months`, and `Opening Accumulated Depreciation = 40,000,000`, **Then** the asset is saved with Remaining Net Book Value equal to `80,000,000`.
2. **Given** the Fixed Asset registration form, **When** the accountant enters `Opening Accumulated Depreciation` greater than `Original Cost` or negative, **Then** the system rejects the submission with a clear validation message.

---

### User Story 3 - Detailed Monthly Depreciation Breakdown (`Bảng tính khấu hao chi tiết`) (Priority: P1)

As a chief accountant closing a monthly period, I want to view a per-asset breakdown of monthly depreciation for the selected period (`Hao mòn đầu kỳ`, `Khấu hao kỳ này`, `Hao mòn cuối kỳ`, `Giá trị còn lại`, `TK Chi phí`, `Số chứng từ`) and run depreciation directly from that view.

**Why this priority**: In MISA AMIS and Fast Business, accountants verify the exact per-asset depreciation table before and after posting monthly depreciation; summary totals alone are insufficient for audit review.

**Independent Test**: Can be tested independently by running depreciation for an open period and viewing the detailed breakdown tab, verifying each active asset's opening, current-period, and closing accumulated depreciation columns balance with the posted voucher.

**Acceptance Scenarios**:

1. **Given** an open accounting period with active depreciable assets, **When** the accountant runs monthly depreciation from the Depreciation Breakdown tab, **Then** the system posts the accounting voucher and displays one breakdown row per depreciated asset with Opening Accum, Period Charge, Closing Accum, Remaining NBV, Expense Account, and Voucher Number.
2. **Given** a period where depreciation was already run, **When** the accountant selects that period in the Depreciation Breakdown tab, **Then** the saved per-asset depreciation schedule is displayed immediately without re-posting.

---

### User Story 4 - Disposal History & Statutory Fixed Asset Register (`Mẫu S21-DN`) (Priority: P2)

As an accountant preparing statutory books and audit files, I want a dedicated Disposal / Write-off History tab (`Lịch sử Ghi giảm / Thanh lý`) and a Fixed Asset Register view (`Sổ TSCĐ — Mẫu S21-DN`) filterable by fiscal year so all asset increases, depreciation, and disposals are reviewable and printable in statutory format.

**Why this priority**: Statutory compliance under Circular 99/2025/TT-BTC and Circular 133/2016/TT-BTC requires maintaining the `S21-DN` Fixed Asset Register alongside disposal records.

**Independent Test**: Can be tested independently by opening the Disposal History tab to verify liquidated assets and opening the `Sổ TSCĐ (S21-DN)` tab for a fiscal year to verify increase, accumulated depreciation, and reduction columns.

**Acceptance Scenarios**:

1. **Given** one or more disposed fixed assets, **When** the accountant opens the Disposal History tab, **Then** each disposal shows Asset Code/Name, Disposal Date, Original Cost, Accumulated Depreciation, Remaining NBV, Proceeds, Gain/Loss, and Linked Voucher Number.
2. **Given** active and disposed assets for a fiscal year, **When** the accountant views `Sổ TSCĐ (Mẫu S21-DN)`, **Then** the register displays statutory columns (Asset Info, Increase Date/Cost, Depreciation Rate/Annual Charge/Accumulated, Reduction Date/Reason) and supports print-ready output.

---

### Edge Cases

- What happens when an accountant attempts to run depreciation for a closed accounting period? The system blocks the action and displays a period-closed notice while still allowing read-only inspection of historical depreciation breakdowns.
- What happens when an asset's remaining net book value is smaller than a full monthly charge? The final month's depreciation is capped at the remaining net book value so accumulated depreciation never exceeds original cost.
- What happens when an asset has already been disposed (`Thanh lý / Nhượng bán`)? It is excluded from future monthly depreciation runs, and its metadata cannot be reactivated or edited.
- What happens when the user switches to a different client company while viewing the Fixed Assets workspace? All KPIs, open drawers, filters, and asset lists reset cleanly to the newly selected client's data with zero cross-client leakage.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Fixed Assets workspace MUST display a 4-card summary KPI strip (`Tổng Nguyên giá`, `Đã khấu hao lũy kế`, `Giá trị còn lại`, `Tài sản đang khấu hao`) derived strictly from the active client's live asset data using exact decimal arithmetic.
- **FR-002**: Users MUST be able to search fixed assets by code or name and filter by lifecycle status (`Tất cả`, `Đang khấu hao`, `Đã khấu hao hết`, `Đã ghi giảm`).
- **FR-003**: Clicking a fixed asset MUST open an Asset Card detail drawer (`Thẻ TSCĐ`) displaying asset classification, GL accounts, depreciation progress, and per-period depreciation history.
- **FR-004**: Users MUST be able to edit non-financial metadata of an active, non-disposed fixed asset (Asset Name, Expense Account, Active flag) with changes recorded in the audit trail, while Original Cost and Acquisition Date remain immutable after creation.
- **FR-005**: Fixed asset registration MUST support an optional `Opening Accumulated Depreciation` (`Đã khấu hao lũy kế đầu kỳ`, defaulting to `0`), validated to be non-negative and less than or equal to `Original Cost`.
- **FR-006**: The system MUST provide a per-period Detailed Depreciation Breakdown view listing every asset depreciated in a given period alongside its Opening Accumulated, Period Depreciation, Closing Accumulated, Remaining NBV, Expense Account, and Accounting Voucher Reference.
- **FR-007**: The workspace MUST organize Fixed Assets and Prepaid Expenses into clear tabs: `Danh sách TSCĐ`, `Bảng tính khấu hao`, `Ghi giảm / Thanh lý`, `Sổ TSCĐ (S21-DN)`, and `Chi phí trả trước (242)`.
- **FR-008**: The `Sổ TSCĐ (Mẫu S21-DN)` view MUST display statutory asset register columns for a selected fiscal year and provide a clean print layout.

### Key Entities

- **Fixed Asset (`Tài sản cố định`)**: Represents a tangible or intangible fixed asset (`211`/`213`) with immutable cost/start date, opening and cumulative depreciation (`214`), remaining NBV, useful life in months, expense account (`641`/`642`/`627`), active flag, and disposal status.
- **Asset Depreciation Schedule Entry (`Chi tiết khấu hao kỳ`)**: Represents one asset's calculated and posted depreciation charge for a specific accounting period, linking the asset, period, charge amount, and generated accounting voucher.
- **Fixed Asset Disposal (`Chứng từ ghi giảm / Thanh lý`)**: Represents the permanent retirement/sale of an asset, capturing disposal date, proceeds, VAT, net book value write-off (`811`), income (`711`), and linked accounting voucher.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can inspect total asset portfolio values, locate any asset, and open its full depreciation card in under 5 seconds.
- **SC-002**: 100% of migrated assets with prior accumulated depreciation compute exact remaining net book value and cap final depreciation without exceeding original cost.
- **SC-003**: Monthly depreciation breakdown totals reconcile 100% to the posted General Ledger depreciation voucher amount for every period.
- **SC-004**: Switching client companies resets all Fixed Asset drawers, filters, and tables with zero cross-client data bleed.

## Assumptions

- Existing fixed asset disposal (`214`/`811`/`711`/`3331`) and prepaid expense (`242`) workflows remain intact and are integrated into the upgraded tabbed workspace.
- Statutory depreciation method remains straight-line monthly (`Nguyên giá / Số tháng sử dụng`) per Circular 45/2013/TT-BTC and Circular 99/2025/TT-BTC; declining-balance or units-of-production methods are out of scope for this feature.
- Physical inventory count (`Kiểm kê TSCĐ`) and inter-department asset transfers (`Điều chuyển bộ phận`) remain deferred to a future enterprise phase.
