# Feature Specification: AP Hub (331), Supplier Drawer, Payment Pre-Fill & Standalone Debt Clearing (`Cấn trừ công nợ`)

**Feature Branch**: `032-ap-and-debt-clearing`

**Created**: 2026-12-30

**Status**: Draft

**Input**: User description: "Accounts Payable (331) Hub symmetrical to AR (131) with Supplier Aging Drawer and AP Payment FIFO pre-fill, plus standalone Cấn trừ công nợ (post-hoc debt clearing) for both 131 (Customers) and 331 (Suppliers)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Monitor AP KPIs, Supplier Aging, and Unpaid Purchase Bills (Priority: P1)

An accountant or firm reviewer opens the AR/AP Hub and switches to Accounts Payable (`331`) views to see total payables (`Tổng phải trả 331`), current (`0-30 days`), overdue (`>30 days`), and unapplied supplier advances (`Trả trước NCC chưa cấn trừ`) as of the cut-off date, alongside a searchable supplier aging list and an `Hóa đơn mua chưa trả` tab.

**Why this priority**: Gives accountants immediate visibility into upcoming and overdue vendor bills (`331`) symmetrical to receivables (`131`), preventing missed payment deadlines and duplicate payments.

**Independent Test**: Open the AR/AP Hub for a client with posted purchase invoices, partial supplier payments, and supplier advance deposits; verify AP KPIs, supplier rows, unpaid purchase bills, and `331` aging buckets match the ledger as of the selected cut-off date.

**Acceptance Scenarios**:

1. **Given** a client has unpaid purchase invoices and unapplied supplier advances as of `2026-12-30`, **When** the user views the `Phải trả người bán (331)` section, **Then** the screen displays four AP KPI totals (`Tổng phải trả (331)`, `Trong hạn (0-30 ngày)`, `Quá hạn (> 30 ngày)`, `Trả trước NCC (chưa cấn trừ)`) and a searchable supplier table.
2. **Given** the user opens the `Hóa đơn mua chưa trả` tab, **When** unpaid or partially paid supplier bills exist, **Then** each bill displays its document number, posting date, supplier code and name, currency, original amount, paid amount, remaining open amount, and a 1-click `Trả tiền` action.
3. **Given** any AP data query fails, **When** the error occurs, **Then** the screen displays a clear error alert and never falls back to sample balances.

---

### User Story 2 - Inspect Supplier Aging & Unpaid Bills in a Slide-Over Drawer (Priority: P2)

From the `Phải trả người bán (331)` table, an accountant clicks a supplier row or `Chi tiết` to open a slide-over drawer showing that supplier's aging buckets (`0-30`, `31-60`, `61-90`, `>90` days), unapplied supplier advance balance, net payable balance, and unpaid purchase bills, with a `Trả tiền NCC này` action.

**Why this priority**: Lets reviewers inspect individual supplier debt and open bills without losing their search filter or scroll position.

**Independent Test**: Click a supplier row; verify the drawer displays that supplier's exact `331` aging buckets, unapplied advances, open purchase bills, and clicking `Trả tiền NCC này` opens the Payment form pre-selected to that supplier.

**Acceptance Scenarios**:

1. **Given** a supplier has unpaid bills and an advance deposit, **When** the user clicks the supplier row or `Chi tiết`, **Then** a slide-over drawer displays the supplier's aging breakdown, unapplied advances, net balance, and unpaid bills.
2. **Given** the drawer is open, **When** the user clicks `Trả tiền NCC này`, **Then** the user navigates to the Payment screen in supplier payment mode with that supplier pre-selected.

---

### User Story 3 - Record 1-Click Pre-Filled Supplier Payment with FIFO Clearing (Priority: P1)

When an accountant clicks `Trả tiền` from a supplier row, supplier drawer, or unpaid purchase bill, the Payment screen opens in supplier payment mode (`331`) pre-filled with that supplier (and optionally that bill's remaining open amount), and supports `Tự động cấn trừ FIFO` across multiple open purchase bills.

**Why this priority**: Streamlines vendor bill settlement and ensures lump-sum vendor payments clear oldest bills first without manual entry errors.

**Independent Test**: Click `Trả tiền` on an unpaid purchase bill or use `Tự động cấn trừ FIFO` for a supplier with multiple bills; verify exact decimal allocation and atomic posting.

**Acceptance Scenarios**:

1. **Given** the user clicks `Trả tiền` on a specific unpaid purchase bill, **When** the Payment screen opens, **Then** supplier payment mode is active, the supplier is pre-selected, the payment amount defaults to the bill's open amount, and that bill's clearing input is pre-filled.
2. **Given** a supplier has multiple unpaid bills and the user enters a lump-sum payment, **When** the user clicks `Tự động cấn trừ FIFO`, **Then** the amount is distributed chronologically from oldest bill to newest bill using exact decimal arithmetic.

---

### User Story 4 - Standalone `Cấn trừ công nợ` (Post-Hoc Clearing for 131 & 331) (Priority: P1)

When a business pays a supplier deposit (`Ứng trước NCC 331`) or receives a customer advance (`Khách ứng trước 131`) before the invoice exists—or records a return/credit memo—the accountant opens the `Cấn trừ công nợ` screen, selects the partner (`131` Customer or `331` Supplier) and currency, sees unapplied credit/advance documents on one side and open invoices on the other, and pairs them to close the open invoices without creating a new cash or bank receipt/payment.

**Why this priority**: Essential for Vietnamese SME accounting accuracy; without post-hoc clearing, advance deposits and later invoices remain permanently open on opposite sides, distorting invoice-level aging reports even when the General Ledger balance is zero.

**Independent Test**: Post an advance payment to a supplier (no invoice yet), then post a purchase invoice for the same supplier; open `Cấn trừ công nợ`, pair the advance with the invoice, confirm, and verify the invoice's remaining open amount decreases to zero, aging updates, and no duplicate cash/bank voucher is created.

**Acceptance Scenarios**:

1. **Given** a supplier has an unapplied advance payment (`100M`) and a later open purchase invoice (`200M`), **When** the accountant opens `Cấn trừ công nợ`, selects that supplier, pairs `100M` from the advance to the invoice, and confirms clearing, **Then** the open invoice remaining balance becomes `100M`, the unapplied advance becomes `0`, and an immutable audit entry is recorded.
2. **Given** a customer has an unapplied receipt or sales return credit and an open sales invoice, **When** the accountant clears them in `Cấn trừ công nợ`, **Then** the sales invoice's open amount is reduced accordingly and the aging report reflects the cleared state.
3. **Given** the total clearing amount exceeds either the selected unapplied credit's remaining balance or the target invoice's remaining open amount, **When** the user submits, **Then** the system rejects the request with a clear validation error and leaves balances unchanged.
4. **Given** the user submits the same clearing request twice with the same idempotency key, **When** the second request arrives, **Then** the system treats it idempotently without double-clearing.
5. **Given** a clearing involves foreign-currency documents settled at different exchange rates, **When** clearing is confirmed, **Then** realized exchange rate gain/loss is accounted for and period-lock rules are enforced for the clearing date.

---

### Edge Cases

- **Closed accounting period**: If clearing posts realized foreign-exchange difference (`515`/`635`) on a date inside a closed period, the system rejects the clearing with a period-closed error.
- **Mismatched partner or currency**: Clearing documents belonging to different partners or incompatible currencies is rejected.
- **Reversed/voided documents**: Reversed vouchers never appear as available unapplied credits or open invoices for clearing.
- **Partial clearing**: A single unapplied advance may be partially cleared across multiple invoices, or multiple advances may clear a single invoice, as long as each document's remaining unapplied/open amount is never exceeded.
- **Client switch / logout**: Switching client companies or logging out clears all AP filters, drawer selections, clearing selections, and payment drafts.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The AR/AP Hub MUST provide AP (`331`) visibility symmetrical to AR (`131`), including four AP KPI cards (`Tổng phải trả (331)`, `Trong hạn (0-30 ngày)`, `Quá hạn (> 30 ngày)`, `Trả trước NCC (chưa cấn trừ)`), a searchable `Phải trả người bán (331)` table, and an `Hóa đơn mua chưa trả` tab.
- **FR-002**: Clicking a supplier row or `Chi tiết` in `Phải trả người bán (331)` MUST open a slide-over drawer showing that supplier's aging breakdown (`0-30`, `31-60`, `61-90`, `>90` days), unapplied advance balance, net balance, unpaid purchase bills, and a `Trả tiền NCC này` action.
- **FR-003**: Clicking `Trả tiền` from a supplier row, drawer, or unpaid purchase bill MUST open the Payment screen in `AP_PAYMENT` mode pre-filled with that supplier (and bill open amount when launched from a bill) with `Tự động cấn trừ FIFO`.
- **FR-004**: The system MUST provide a standalone `Cấn trừ công nợ` capability supporting both `CUSTOMER` (`131`) and `SUPPLIER` (`331`) partners to pair unapplied `DECREASE` documents (advances, unapplied receipts/payments, returns) with open `INCREASE` invoices.
- **FR-005**: Standalone `Cấn trừ công nợ` MUST validate that total cleared amount does not exceed the available unapplied credit of each source document or the remaining open amount of each target invoice, and MUST enforce idempotency and atomic audit logging.
- **FR-006**: For VND-to-VND clearing, standalone `Cấn trừ công nợ` MUST update invoice-level clearing records without creating duplicate cash, bank, or General Ledger entries; for foreign-currency clearing with rate differences, it MUST record realized FX gain/loss inside an open accounting period.
- **FR-007**: All monetary sums, KPIs, and clearing validations MUST use exact decimal arithmetic (zero floating-point calculations), and all failed data fetches MUST display explicit error alerts without sample fallbacks.

### Key Entities

- **Supplier Payable Summary**: Aggregated payable position (`331`) for one supplier as of a cut-off date (aging buckets, unapplied supplier advances, net payable balance).
- **Unapplied Credit Document (`Chứng từ chưa cấn trừ`)**: A posted `DECREASE` subledger document (advance receipt/payment, partial unallocated settlement, or return) with remaining unapplied amount `> 0`.
- **Open Payable/Receivable Invoice**: A posted `INCREASE` subledger document with remaining open amount `> 0`.
- **Debt Clearing Pair (`Cấn trừ công nợ`)**: An atomic link assigning an exact monetary amount from an unapplied credit document to an open invoice for the same partner.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can locate any overdue supplier bill and initiate a pre-filled payment in at most 2 clicks from the AR/AP Hub.
- **SC-002**: After pairing an advance deposit with a later invoice via `Cấn trừ công nợ`, the invoice's open amount and the partner's unapplied advance both drop by the exact cleared amount, and aging buckets reflect zero false overdue debt.
- **SC-003**: 100% of clearing operations preserve subledger-to-GL reconciliation (`131` and `331` subledger totals match GL balances) with zero duplicate cash/bank entries.
- **SC-004**: Switching client companies resets all AP and clearing state with zero cross-client data leakage.

## Assumptions

- Existing subledger tables (`ar_ap_ledger`, `ar_ap_allocations`) and FX realization logic (`515`/`635`) are reused for standalone `Cấn trừ công nợ`.
- Aging buckets (`0-30`, `31-60`, `61-90`, `>90` days) continue to be calculated from each invoice's posting date relative to the selected cut-off date.
- Un-clearing (reversing a standalone clearing link) is handled by voiding/reversing the underlying document or a dedicated future un-clear action if needed; this slice focuses on atomic clearing (`Cấn trừ công nợ`) + existing void-reversal safety.
