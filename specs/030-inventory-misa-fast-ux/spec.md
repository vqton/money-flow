# Feature Specification: Inventory Module UX & Multi-Line Warehouse Operations (Nâng cấp Phân hệ Kho)

**Feature Branch**: `030-inventory-misa-fast-ux`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: User description: "Upgrade Inventory module (Phân hệ Kho) to MISA AMIS / FAST Business UX: (1) InventoryListPage with KPI summary bar, movement log filters, and real-time Stock-On-Hand tab by Warehouse & SKU; (2) Multi-line InventoryFormPage supporting Receipt, Issue, and Internal Warehouse Transfer (GL = 0) with live on-hand stock display per line; (3) InventoryValuationPage with clearer Period WAVG & GL 15x reconciliation breakdown."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Real-Time Stock-On-Hand & Filtered Movement Log (Kho: Nhật ký & Tồn kho tức thời) (Priority: P1)

A warehouse accountant opens the Inventory screen to review recent stock movements and check current quantities and values on hand per warehouse and item. They see a KPI summary bar (total inventory value, period receipts, period issues, active SKU count), filter the movement log by warehouse, movement type (`RECEIPT`, `ISSUE`, `TRANSFER`), or search term, and switch to the "Stock On Hand" (`Tồn kho tức thời`) tab to inspect exact quantities, current weighted-average unit costs, and total inventory values per warehouse and item.

**Why this priority**: In daily operations, accountants and warehouse keepers check live stock availability before issuing or transferring goods, and review movement logs by warehouse without exporting spreadsheets.

**Independent Test**: Can be fully tested by querying the live stock-on-hand balances and movement logs, verifying KPI totals and warehouse/type filters update the displayed rows accurately using exact decimal formatting, and verifying error alerts render when API calls fail.

**Acceptance Scenarios**:

1. **Given** an active client company with inventory receipts, issues, and transfers, **When** the accountant opens the Inventory page, **Then** the KPI bar displays total inventory value, receipt total, issue total, and SKU count, and the movement log displays all movements with warehouse and type filters.
2. **Given** the accountant switches to the "Stock On Hand" (`Tồn kho tức thời`) tab, **When** they filter by warehouse or SKU, **Then** the table displays current quantity on hand, current average unit cost, and total value for each warehouse-item pair.

---

### User Story 2 - Multi-Line Warehouse Receipt, Issue & Internal Transfer (Lập Phiếu Kho Đa dòng) (Priority: P1)

A warehouse accountant needs to receive, issue for internal consumption/expense, or transfer multiple items between warehouses in a single voucher. They open the Warehouse Voucher form, choose Receipt (`Nhập kho`), Issue (`Xuất kho`), or Internal Transfer (`Chuyển kho nội bộ` with explicit zero-GL notice), select the warehouse(s) and counterpart account (for non-transfer movements), add multiple item lines (seeing live stock-on-hand at the selected warehouse for each item), and post the voucher atomically.

**Why this priority**: Issuing 5–10 office supplies/raw materials or transferring multiple SKUs between branches one item at a time is slow and fragments audit trails. Multi-line posting with deterministic lock ordering keeps inventory and GL atomic.

**Independent Test**: Can be fully tested by posting a 2-line internal warehouse transfer (confirming source warehouse decreases, destination warehouse increases, and zero GL entries are created) and a 2-line receipt/issue, plus verifying insufficient-stock rejection rolls back all lines atomically.

**Acceptance Scenarios**:

1. **Given** an open accounting period and stocked items in a source warehouse, **When** the accountant posts a multi-line Internal Transfer (`Chuyển kho`) to a destination warehouse, **Then** the source warehouse balances decrease, destination warehouse balances increase at exact moving-average cost, and zero GL entries are posted.
2. **Given** an open accounting period, **When** the accountant posts a multi-line Receipt (`Nhập kho`) or Issue (`Xuất kho`) with a valid detail counterpart account, **Then** inventory balances, movements, and balanced GL entries (`Dr/Cr 15x`) are posted atomically.
3. **Given** a multi-line Issue or Transfer where one line exceeds available stock, **When** the user submits, **Then** the entire voucher is rejected without partial stock deduction.

---

### User Story 3 - Period Weighted-Average Costing & GL 15x Reconciliation Clarity (Priority: P2)

A chief accountant runs end-of-month periodic weighted-average costing (`BQGQ cuối kỳ`) and verifies that inventory subledger values reconcile 100% with General Ledger inventory accounts (`152`, `155`, `156`) before closing the period.

**Why this priority**: Clear reconciliation status (`Cân bằng` vs `Lệch`) and per-SKU costing deltas prevent Period Close surprises.

**Independent Test**: Can be tested by viewing the Valuation & Reconciliation screen, verifying the GL `15x` vs Inventory balance comparison badge, and triggering periodic costing recalculation in an open period.

**Acceptance Scenarios**:

1. **Given** an open period with inventory movements, **When** the chief accountant opens the Inventory Valuation & Reconciliation screen, **Then** the system displays GL `15x` balance, Inventory subledger total, exact variance, and per-item WAVG recalculation results.

---

### User Story 4 - Idempotency, Period Lock & Client-Switch Isolation (Priority: P3)

Duplicate submissions of multi-line warehouse vouchers with the same idempotency key return the original result without double-counting stock (even after stock depletion or period close). Closed periods reject new warehouse postings. Switching client companies clears all cached balances and form drafts.

**Why this priority**: Protects multi-line inventory operations against double-posting, closed-period tampering, and cross-client data leaks.

**Independent Test**: Can be tested by retrying an identical multi-line transfer/issue after stock depletion (replays `200 OK`), attempting a new transfer in a closed period (`422 PERIOD_CLOSED`), and verifying client-switch cache/key reset.

**Acceptance Scenarios**:

1. **Given** a posted multi-line warehouse transfer or issue, **When** the identical request is retried with the same idempotency key, **Then** the system replays the original result without deducting or transferring stock again.
2. **Given** a closed accounting period, **When** a user attempts to post a new warehouse voucher in that period, **Then** the system rejects it with a period-closed error.

### Edge Cases

- **Same Source & Destination Warehouse**: Internal transfers where source warehouse equals destination warehouse must be rejected cleanly.
- **Duplicate Item Lines in One Voucher**: Selecting the same item on multiple lines in a single multi-line issue/transfer must aggregate total requested quantity when checking stock availability so two lines cannot collectively overdraw stock.
- **Backward Compatibility**: Existing single-line warehouse endpoints (`goods-receipts`, `goods-issues`, `transfers`) remain intact so no existing integrations break.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST provide a live Stock-On-Hand query (`by warehouse and item`) alongside the existing movement log so the Inventory List screen can display both `Nhật ký Nhập / Xuất / Chuyển` and `Tồn kho tức thời` tabs plus KPI summary totals.
- **FR-002**: System MUST support multi-line warehouse vouchers (`RECEIPT`, `ISSUE`, `TRANSFER`) atomically in a single transaction with deterministic ascending item locking after period-lock verification.
- **FR-003**: System MUST enforce `source_warehouse_id != destination_warehouse_id` for `TRANSFER` and post zero GL lines for internal transfers while preserving exact moving-average cost.
- **FR-004**: System MUST display live available stock at the selected warehouse for each item line on `InventoryFormPage` and reject any multi-line `ISSUE`/`TRANSFER` that exceeds available stock (aggregating duplicate item lines).
- **FR-005**: System MUST check idempotency before period-lock and stock-lock checks so identical retries replay cleanly without duplicate stock changes.
- **FR-006**: System MUST compute all quantities, unit costs, totals, and variances using exact decimal arithmetic with zero floating-point drift.
- **FR-007**: System MUST upgrade `InventoryListPage`, `InventoryFormPage`, and `InventoryValuationPage` to match the MISA AMIS / FAST Business wireframes with date-aware period-lock enforcement and explicit error `Alert`s (no sample fallback).

### Key Entities *(include if feature involves data)*

- **Stock-On-Hand Balance**: Warehouse, Item (SKU, name, UOM), quantity on hand, total inventory value, and derived moving-average unit cost.
- **Multi-Line Warehouse Voucher**: Movement type (`RECEIPT`, `ISSUE`, `TRANSFER`), warehouse(s), posting date, counterpart account (for `RECEIPT`/`ISSUE`), description, idempotency key, and 1..N item lines.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can inspect live stock-on-hand per warehouse/SKU and filter movement history in under 5 seconds without exporting data.
- **SC-002**: Accountants can post multi-item warehouse receipts, issues, or transfers in one atomic submission in under 60 seconds.
- **SC-003**: 100% of multi-line transfers preserve total inventory value across warehouses with exact `0.00` GL impact, and 100% of receipts/issues keep `GL 15x` reconciled with Inventory subledger.
- **SC-004**: 100% of monetary and quantity calculations use exact decimal arithmetic with zero floating-point rounding drift.

## Assumptions

- Existing master data (Warehouses, Items, COA, Accounting Periods) are configured for the active client company.
- Existing single-line endpoints (`goods-receipts`, `goods-issues`, `transfers`) and `periodic_costing` / `reconciliation` endpoints remain intact.
