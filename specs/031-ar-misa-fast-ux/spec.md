# Feature Specification: AR Hub, Customer Aging Drawer & FIFO Receipt Clearing

**Feature Branch**: `031-ar-misa-fast-ux`

**Created**: 2026-12-30

**Status**: Draft

**Input**: User description: "MISA AMIS + FAST Business inspired Accounts Receivable (AR) screens for money-flow using the Vietnamese term 'Cấn trừ công nợ': AR Hub with KPI strip and open-invoice tab, Customer AR Detail Drawer, and Receipt & Invoice Clearing form with FIFO auto-allocation."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Monitor Accounts Receivable KPIs, Customer Aging, and Open Invoices (Priority: P1)

An accountant or firm reviewer opens the Accounts Receivable / Payable Hub to immediately see total receivables (`131`), current (`0-30 days`), overdue (`>30 days`), and unapplied customer advances (`Tiền ứng trước / chưa cấn trừ`) as of a chosen cut-off date, and can switch between a Customer Summary view, an Open Invoices view, and Aging Breakdown views.

**Why this priority**: Accountants serving multiple SMEs need instant visibility into who owes money, which invoices are unpaid, and how old the debt is before taking collection action.

**Independent Test**: Open the AR/AP Hub for a client with posted sales invoices, partial collections, and unapplied customer advances; verify all four KPI cards, customer rows, open-invoice rows, and aging buckets match the client's ledger as of the selected cut-off date.

**Acceptance Scenarios**:

1. **Given** a client has open customer invoices and unapplied advances as of `2026-12-30`, **When** the user opens the AR/AP Hub, **Then** the screen displays four KPI totals (`Tổng phải thu 131`, `Trong hạn 0-30 ngày`, `Quá hạn >30 ngày`, `Tiền ứng trước chưa cấn trừ`) and a searchable customer list.
2. **Given** the user changes the cut-off date (`Ngày chốt`) or enters a customer code, name, or Tax Code (`MST`) in the search box, **When** the view refreshes, **Then** the KPI totals, customer aging amounts, and filtered rows update accordingly.
3. **Given** the user switches to the `Hóa đơn chưa thu` tab, **When** open invoices exist, **Then** each unpaid or partially paid customer invoice is listed with its document number, posting date, customer name, currency, original amount, collected amount, remaining open amount, and a 1-click `Thu tiền` action.
4. **Given** data loading fails, **When** the error occurs, **Then** the screen displays a clear error alert instead of showing placeholder or sample balances.

---

### User Story 2 - Inspect Customer Aging & Open Invoices in a Slide-Over Drawer (Priority: P2)

From the customer list in the AR/AP Hub, an accountant clicks a customer row (or `Chi tiết`) to open a slide-over drawer showing that customer's aging buckets (`0-30`, `31-60`, `61-90`, `>90` days), unapplied advance balance, net receivable balance, and list of open invoices, with a direct action to collect payment for that customer.

**Why this priority**: Keeps the accountant in context without losing filters or scroll position when reviewing individual customer debt before calling the customer or recording a receipt.

**Independent Test**: Click any customer row in the AR/AP Hub; verify the drawer opens with that customer's exact aging buckets, unapplied credits, and open invoices, and clicking `Thu tiền KH này` opens the customer receipt screen pre-selected to that customer.

**Acceptance Scenarios**:

1. **Given** a customer has open invoices across multiple aging buckets, **When** the user clicks the customer row or `Chi tiết`, **Then** a slide-over drawer opens displaying the customer's code, name, Tax Code, aging bucket breakdown, unapplied advances, net balance, and open invoice list.
2. **Given** the drawer is open, **When** the user clicks `Thu tiền KH này`, **Then** the user is taken to the Customer Receipt screen with that customer pre-selected and their open invoices loaded for clearing (`Cấn trừ công nợ`).

---

### User Story 3 - Record Customer Receipt with 1-Click Pre-Fill & FIFO Auto-Clearing (Priority: P1)

When an accountant clicks `Thu tiền` from an open invoice, customer row, or the customer drawer, the Customer Receipt form opens pre-filled with that customer (and optionally that specific invoice's open amount). For multi-invoice receipts, the user can click `Tự động cấn trừ FIFO` to automatically distribute the receipt amount across open invoices from oldest to newest.

**Why this priority**: Eliminates manual re-selection of customers and tedious line-by-line typing when a customer pays multiple invoices in one lump sum.

**Independent Test**: Launch Customer Receipt from a specific open invoice or click `Tự động cấn trừ FIFO` on a customer with multiple open invoices; verify exact decimal allocation, zero leftover rounding error, and clean posting.

**Acceptance Scenarios**:

1. **Given** the user clicks `Thu tiền` on a specific open invoice in `Hóa đơn chưa thu`, **When** the Customer Receipt form opens, **Then** the customer is pre-selected, the receipt amount defaults to that invoice's remaining open amount (when no other amount is entered), and that invoice's clearing (`Cấn trừ`) input is pre-filled.
2. **Given** a customer has 3 open invoices (100M, 150M, 200M) sorted chronologically and the user enters a receipt of `220M`, **When** the user clicks `Tự động cấn trừ FIFO`, **Then** the system allocates `100M` to the 1st invoice, `120M` to the 2nd invoice, and `0` to the 3rd invoice, showing `Đã cấn trừ: 220M` and `Chưa cấn trừ: 0`.
3. **Given** the user enters a receipt amount larger than total open invoices, **When** `Tự động cấn trừ FIFO` is clicked, **Then** all open invoices are fully cleared and the remainder is clearly displayed as `Tiền ứng trước chưa cấn trừ`.
4. **Given** the user switches client companies or logs out, **When** returning to the AR Hub or Receipt screen, **Then** no previous client's customer selection, drawer state, or clearing amounts leak into the new session.

---

### Edge Cases

- **Closed accounting period**: If the receipt's posting date falls in a closed or unmatched accounting period, the receipt form displays the period-lock warning and prevents posting.
- **Foreign-currency invoices & receipts**: Open invoices in foreign currency display their original currency and open foreign amount; clearing calculations preserve exact decimal precision without floating-point drift.
- **Customer with zero open invoices but unapplied advance**: Appears in customer aging/summary with negative net balance (`Tiền ứng trước chưa cấn trừ > 0`) and an empty open-invoice list in the drawer.
- **Voided/reversed invoices or receipts**: Reversed documents are excluded from open invoices and do not appear as collectible debt.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The AR/AP Hub MUST display four KPI summary cards for Accounts Receivable (`131`) as of the selected cut-off date: `Tổng phải thu (131)`, `Trong hạn (0-30 ngày)`, `Quá hạn (>30 ngày)`, and `Tiền ứng trước (chưa cấn trừ)`.
- **FR-002**: The AR/AP Hub MUST support filtering by cut-off date (`Ngày chốt`) and searching customers by code, name, or Tax Code (`MST`), plus exporting the summary report to Excel.
- **FR-003**: The AR/AP Hub MUST provide tabs for `Phải thu theo Khách hàng (131)`, `Hóa đơn chưa thu`, `Tuổi nợ 131`, and `Phải trả (331)`.
- **FR-004**: The `Hóa đơn chưa thu` tab MUST list all unpaid or partially paid customer invoices with document number, posting date, customer name, currency, original amount, collected amount, remaining open amount, and a `Thu tiền` action button.
- **FR-005**: Clicking a customer row or `Chi tiết` in `Phải thu theo Khách hàng (131)` MUST open a slide-over drawer displaying that customer's aging breakdown (`0-30`, `31-60`, `61-90`, `>90` days), unapplied advance balance, net balance, open invoices, and a `Thu tiền KH này` action.
- **FR-006**: Navigating to the Customer Receipt screen from an AR customer row, drawer, or open invoice MUST pre-select the target customer (`AR_RECEIPT` mode) and, when launched from a specific invoice, pre-fill that invoice's clearing amount.
- **FR-007**: The Customer Receipt screen MUST label invoice matching consistently as `Cấn trừ công nợ` / `Cấn trừ vào hóa đơn chưa thu` and provide a `Tự động cấn trừ FIFO` action that distributes the entered receipt amount across open invoices ordered by posting date ascending, plus a `Xóa cấn trừ` reset action.
- **FR-008**: All monetary totals, KPI cards, and FIFO clearing distributions MUST use exact decimal arithmetic (zero floating-point calculations) and clear client-scoped state on client switch or logout.
- **FR-009**: When data queries fail, the UI MUST render an explicit error alert and never fall back to hardcoded sample data.

### Key Entities

- **Customer Receivable Summary**: Aggregated receivable position for one customer as of a cut-off date (aging buckets `0-30`, `31-60`, `61-90`, `>90` days, unapplied advances, and net balance).
- **Open Receivable Invoice**: An unpaid or partially paid posted customer invoice (`INCREASE` on `131`) with original amount, allocated amount, remaining open amount, currency, and posting date.
- **Receipt Clearing Allocation (`Cấn trừ công nợ`)**: The assignment of a monetary amount from a customer receipt to a specific open receivable invoice.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can locate an overdue customer or unpaid invoice and open a pre-filled receipt form in at most 2 clicks from the AR/AP Hub.
- **SC-002**: Multi-invoice FIFO clearing (`Tự động cấn trừ FIFO`) distributes a lump-sum receipt across 10+ open invoices in a single click with zero rounding discrepancy against exact decimal totals.
- **SC-003**: 100% of AR KPIs, drawer balances, and open-invoice amounts match the client's underlying ledger and aging report as of the selected cut-off date.
- **SC-004**: Switching between client companies resets all AR filters, drawer selections, and receipt pre-fills with zero cross-client data leakage.

## Assumptions

- Existing backend AR endpoints (`open-invoices`, `aging`, `ar-ap/summary`, and customer receipt posting) already provide the required data and atomic clearing persistence; no backend schema or API changes are required for this feature.
- Aging buckets (`0-30`, `31-60`, `61-90`, `>90` days) are calculated from each invoice's posting date relative to the selected cut-off date.
- A standalone post-hoc `Cấn trừ công nợ` screen (linking existing unapplied advance receipts to later invoices without recording a new receipt) is out of scope for this feature and will be specified separately if needed.
