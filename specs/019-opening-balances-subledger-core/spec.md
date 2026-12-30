# Feature Specification: Opening Balance & Subledger Cutover Core (Backend)

**Feature Branch**: `019-opening-balances-subledger-core`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: User description: "focus to backend core first, frontend later, act as a principal CFO, tell me how to process? give me a specs, brd"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Atomic GL + AR/AP + Inventory Opening Balance Cutover (Priority: P1)

As a Chief Accountant / CFO, I want to post opening balances in a single atomic transaction that accepts general ledger balances alongside partner-level AR/AP (`131`/`331`) and warehouse/item-level inventory (`15x`) opening entries so that General Ledger, AR/AP open invoices, and Inventory balances reconcile to zero difference from Day 1.

**Why this priority**: Without subledger opening balances, Day 1 sales issues, AR/AP receipts/payments, aging reports, and weighted-average costing cannot operate on migrated companies.

**Independent Test**: Post an opening balance cutover containing cash/equity GL rows, customer/supplier opening items (`131`/`331`), and warehouse/item opening stock (`156`), and verify that one balanced `OPENING_BALANCES` voucher is posted, open AR/AP invoices appear in open-invoice/aging queries, inventory balances match GL `156`, and all reconciliation endpoints report zero difference.

**Acceptance Scenarios**:

1. **Given** an open accounting period with configured partners, items, and warehouses, **When** an authorized accountant submits GL opening rows, AR/AP partner opening items (`131`/`331`), and inventory opening items (`15x`) whose combined debits equal combined credits (`> 0`), **Then** the system atomically posts the `OPENING_BALANCES` GL voucher, seeds `ar_ap_open_items` and `inventory_balances`/`inventory_movements`, and writes an `OPENING_BALANCES` audit log.
2. **Given** posted opening AR/AP and inventory balances, **When** a subsequent customer receipt, supplier payment, or sales issue occurs, **Then** the settlement allocates against the opening AR/AP item and the sale consumes the opening stock quantity and value.
3. **Given** a repeated cutover request with the same idempotency key and identical payload, **When** retried, **Then** the system replays the original result (`200 OK`) without duplicating vouchers or subledger rows; and if the payload differs for the same key, it rejects with `409 Conflict`.

---

### User Story 2 - Control Account Enforcement & Equilibrium Validation (Priority: P2)

As a Chief Accountant, I want the system to reject naked General Ledger opening rows on subledger control accounts (`131*`, `331*`, `151`–`153`, `155`–`158`) and reject unbalanced or closed-period submissions so that subledger drift is impossible at cutover.

**Why this priority**: Allowing direct GL-only entries on `131`, `331`, or `156` creates permanent reconciliation mismatches that violate audit-grade accounting controls.

**Independent Test**: Attempt to post an opening balance payload containing a direct GL line for `1311` or `1561` without corresponding subledger items, or an unbalanced set of rows, or a date in a closed period, and verify the system rejects with `422` and leaves all ledgers untouched.

**Acceptance Scenarios**:

1. **Given** an opening balance submission containing a direct GL row on `131*`, `331*`, or `151`–`158`, **When** submitted, **Then** the system rejects with `422` (`CONTROL_ACCOUNT_REQUIRES_SUBLEDGER`) instructing the caller to use AR/AP or Inventory opening items.
2. **Given** an opening balance submission in a closed period, or with `SUM(debit) != SUM(credit)`, or negative quantities/values, **When** submitted, **Then** the system rejects with `422` without mutating any table.

---

### User Story 3 - Opening Balance Retrieval & Safe Cutover Replacement (Priority: P3)

As an Accountant, I want to retrieve the complete posted opening balance snapshot (GL lines, AR/AP opening items, and Inventory opening stock) and safely replace an opening cutover if no downstream activity exists so that cutover mistakes discovered before go-live can be corrected non-destructively.

**Why this priority**: Accountants frequently iterate on trial-balance tie-outs before go-live; safe non-destructive replacement preserves auditability (`FULL_REVERSAL`) while blocking overwrites once live transactions exist.

**Independent Test**: Retrieve posted opening balances (`GET`), verify GL + AR/AP + Inventory sections return accurately, replace the cutover before any downstream transactions (confirming prior opening voucher is reversed and subledgers updated), then post a live receipt/sale and confirm subsequent replacement is blocked (`422`).

**Acceptance Scenarios**:

1. **Given** a posted opening cutover, **When** an accountant retrieves opening balances, **Then** the response returns the posting date, GL rows, AR/AP opening items, and Inventory opening stock.
2. **Given** a posted opening cutover with downstream live vouchers, allocations, or inventory movements, **When** replacement is attempted, **Then** the system rejects with `422` to protect ledger integrity.

---

### Edge Cases

- What happens when a partner has both an opening receivable (`131` debit) and an opening advance (`131` credit) on different references? Both items MUST remain distinct in AR/AP subledger and roll up cleanly without improper netting.
- What happens when foreign-currency AR/AP opening items (`USD` + `exchange_rate`) are posted? The subledger item MUST store foreign-currency amount and exchange rate while rolling up VND equivalent (`fc_amount * exchange_rate`, rounded cleanly via `Decimal`) into the GL voucher.
- What happens when opening inventory has `qty_on_hand == 0` and `total_value == 0`? Zero-only rows MUST be ignored cleanly rather than creating zero-value movements.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST accept GL opening rows, AR/AP partner opening items (`131*`, `331*`), and Inventory opening items (`151`–`153`, `155`–`158`) in a single atomic cutover transaction, rolling subledger amounts into the balanced `OPENING_BALANCES` GL voucher (`SUM(debit) == SUM(credit) > 0`).
- **FR-002**: System MUST seed AR/AP open-invoice/advance records (`ar_ap_open_items`) and Inventory balances/movements (`inventory_balances`, `inventory_movements`) atomically so Day 1 settlements, aging, and costing operate without manual adjustments.
- **FR-003**: System MUST reject direct GL-only opening rows on control accounts (`131*`, `331*`, `151`–`153`, `155`–`158`) with `422`, reject closed-period dates with `422`, and enforce idempotency (`200 OK` replay, `409 Conflict` payload mismatch).
- **FR-004**: System MUST return the complete opening cutover snapshot (GL, AR/AP, Inventory) on `GET` and support non-destructive replacement (`FULL_REVERSAL` of prior opening) only when no downstream operational activity exists.
- **FR-005**: System MUST preserve exact `Decimal` / `NUMERIC(18,4)` arithmetic and record an immutable `OPENING_BALANCES` audit log entry inside the posting transaction.

### Key Entities *(include if feature involves data)*

- **Opening Cutover Snapshot**: Atomic cutover anchored to `posting_date`, comprising GL rows, AR/AP partner opening items, and Inventory warehouse/item opening stock.
- **AR/AP Opening Item**: Partner-scoped receivable/payable/advance opening balance (`partner_id`, `account_code`, `reference_no`, `currency_code`, `exchange_rate`, `debit`, `credit`).
- **Inventory Opening Item**: Warehouse-and-item-scoped opening stock (`warehouse_id`, `item_id`, `account_code`, `qty_on_hand`, `total_value`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: After posting an opening cutover, AR/AP Reconciliation (`131`/`331`) and Trading Inventory Reconciliation (`156`) report `difference == 0` and `is_reconciled == true`.
- **SC-002**: `100%` of naked control-account GL opening attempts (`131*`, `331*`, `15x`) are rejected with `422` without mutating database state.
- **SC-003**: All unit tests, live PostgreSQL integration tests (covering GL+AR/AP+Inventory cutover, subsequent settlement/sale, idempotency `200`/`409`, and control-account `422`), `cargo fmt`, and `cargo clippy` pass with zero warnings.

## Assumptions

- Existing `ar_ap_open_items` (or `voucher_lines` + AR/AP allocation queries) and `inventory_balances` / `inventory_movements` tables in `migrations/client/` will be used; any missing columns (e.g., `OPENING` movement type or `opening_balances` metadata) will be added via a new forward-only client migration.
- Frontend UI upgrade (`OpeningBalancesPage.tsx` Fast Business layout) will be implemented in a subsequent feature once this backend core is verified.
