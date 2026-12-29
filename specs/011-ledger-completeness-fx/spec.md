# Feature Specification: Subledger Reversal, Asset Disposal, and Multi-Currency Settlement FX

**Feature Branch**: `011-ledger-completeness-fx`  
**Created**: 2026-12-29  
**Status**: Draft  
**Input**: User description: "/speckit-specify 2+3 (focus on backend logic core for Vietnamese PROD ENV: subledger void/reversal, fixed asset disposal/liquidation, and multi-currency AR/AP settlement realized FX gain/loss)"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Atomic Subledger Void & Reversal (Priority: P1)

As a Chief Accountant, I want to void a posted inventory or construction/service work-in-progress (WIP) voucher in an open accounting period so that operational mistakes are corrected non-destructively while keeping the General Ledger, inventory subledger, and project WIP subledger reconciled to zero difference.

**Why this priority**: In Vietnamese production accounting under Law 88/2015/QH13, accountants cannot delete posted vouchers. Currently, voiding rejects any voucher touching inventory (`151`–`158`) or WIP (`154`, `621`–`623`, `627`), forcing manual workarounds that risk subledger drift.

**Independent Test**: Post an inventory receipt or project WIP cost voucher in an open period, void it with a reason, and verify that a linked contra voucher and contra subledger entries are created, the original voucher is marked reversed, and GL balances match subledger balances.

**Acceptance Scenarios**:

1. **Given** a posted goods receipt, goods issue, warehouse transfer, or purchase/sales inventory voucher in an open period whose reversal does not cause negative on-hand stock, **When** an authorized accountant voids the voucher with a reason, **Then** the system creates a linked contra GL voucher and matching contra inventory movement(s), marks the original voucher as reversed, and records an audit event atomically.
2. **Given** a posted construction or service WIP cost voucher (`154`, `621`–`623`, `627`) in an open period, **When** an authorized accountant voids it, **Then** the system creates a linked contra GL voucher and offsetting contra project-cost entry so project WIP totals and account `154` remain equal.
3. **Given** a voucher in a closed period, an already reversed voucher, a contra-reversal voucher itself, or an inventory receipt whose goods have already been issued (so reversing would create negative stock), **When** an accountant attempts to void it, **Then** the system rejects the request with an explicit business rule error and leaves all ledgers unchanged.

---

### User Story 2 - Fixed Asset Disposal & Liquidation (Priority: P2)

As an Accountant, I want to record the disposal or liquidation (*Nhượng bán / Thanh lý TSCĐ*) of an active fixed asset so that its historical cost and accumulated depreciation are derecognized, any remaining net book value is expensed, any sale proceeds and output VAT are recognized, and monthly depreciation stops automatically.

**Why this priority**: Without asset disposal, retired or sold assets remain active forever and continue generating unlawful monthly depreciation charges, overstating expenses and distorting the Balance Sheet.

**Independent Test**: Create and depreciate a fixed asset for one period, dispose of it in an open period with proceeds and output VAT, and verify that historical cost (`211`/`213`) and accumulated depreciation (`214`) are cleared, NBV goes to `811`, proceeds go to `711`/`3331`, and subsequent depreciation runs skip the disposed asset.

**Acceptance Scenarios**:

1. **Given** an active fixed asset with historical cost and accumulated depreciation in an open period, **When** an accountant disposes of the asset with a disposal date, reason, and zero proceeds (scrapping/liquidation), **Then** the system marks the asset as disposed, posts a balanced voucher debiting accumulated depreciation (`214`) and other expense (`811`) for net book value and crediting fixed asset cost (`211`/`213`), and records an audit event.
2. **Given** an active fixed asset disposed of via sale with positive proceeds and an applicable VAT tier, **When** an accountant submits the disposal with a settlement method (cash, bank, or customer receivable), **Then** the system additionally recognizes the receivable/cash debit, other income (`711`), and output VAT (`3331`) in a balanced entry.
3. **Given** a fixed asset that is already disposed, or a disposal date inside a closed period, **When** an accountant attempts disposal, **Then** the system rejects the request; and for any subsequent period depreciation run, the disposed asset is excluded.

---

### User Story 3 - Multi-Currency AR/AP Settlement & Realized FX Gain/Loss (Priority: P3)

As an Accountant, I want to settle foreign-currency customer receivables (`131`) and supplier payables (`331`) at the actual settlement exchange rate so that foreign-currency open invoices clear completely and realized foreign exchange gains (`515`) or losses (`635`) are booked automatically in VND.

**Why this priority**: Real Vietnamese trading and service SMEs invoice and pay in USD or other foreign currencies; without realized FX gain/loss on settlement, clearing a foreign-currency invoice at a different exchange rate leaves permanent uncollectible VND balances in `131`/`331`.

**Independent Test**: Record a foreign-currency receivable or payable at an initial rate, record a receipt or payment at a different settlement rate allocating to that invoice, and verify that the invoice balance in foreign currency reaches zero, `131`/`331` VND balance clears at the original booked rate, and the VND difference is posted to `515` (gain) or `635` (loss).

**Acceptance Scenarios**:

1. **Given** an open foreign-currency customer invoice booked at an earlier exchange rate, **When** a customer receipt in that foreign currency settles the invoice at a higher VND exchange rate, **Then** the system debits cash/bank (`1112`/`1122`) at the settlement rate, credits `131` at the invoice's original booked rate, and credits realized FX gain (`515`) for the positive VND difference.
2. **Given** an open foreign-currency customer invoice settled at a lower rate (or an open foreign-currency supplier invoice settled at a higher rate), **When** the settlement is posted, **Then** the system debits realized FX loss (`635`) for the unfavorable VND difference so `131`/`331` clears to zero in both foreign currency and VND.
3. **Given** a repeated settlement submission with the same idempotency key, **When** the request is retried, **Then** the system returns the original settlement without duplicating vouchers or FX entries; and if the same key is reused with different amounts, rates, or allocations, the system rejects it as a conflict.

---

### Edge Cases

- What happens when voiding a trading voucher that also created AR/AP open-invoice entries (`131`/`331`) that have already been partially or fully allocated? The system MUST reject the void until the settlement/allocation is reversed first, preventing orphaned allocations.
- What happens when voiding an inventory receipt after a periodic weighted-average COGS recalculation has already closed or locked that period? Closed periods MUST block voiding.
- What happens when a fixed asset has zero remaining net book value (`NBV == 0`) at disposal? The system MUST still derecognize historical cost (`211`/`213`) against accumulated depreciation (`214`) without creating a zero-value `811` line.
- What happens when a foreign-currency settlement is a partial payment against an open invoice? Realized FX gain/loss (`515`/`635`) MUST be calculated proportionally on the settled foreign-currency portion only, leaving the remaining foreign-currency balance at the original booked rate.
- What happens when a foreign-currency settlement attempts to allocate in a currency different from the target invoice's currency? The system MUST reject the currency mismatch before mutating any ledger.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST allow authorized users to void (`FULL_REVERSAL`) posted inventory vouchers and construction/service WIP vouchers in an open accounting period by atomically creating a linked contra GL voucher and matching contra subledger entries (contra inventory movements or contra project-cost WIP entries) and marking the original voucher as reversed.
- **FR-002**: System MUST prevent voiding any inventory voucher if reversing its stock impact would result in negative on-hand quantity for an item/warehouse, and MUST prevent voiding any voucher with active downstream AR/AP settlement allocations.
- **FR-003**: System MUST maintain strict General Ledger to subledger equality (`156`/inventory subledger, `154`/project WIP subledger, `131`/`331`/AR-AP subledger) after every subledger void operation.
- **FR-004**: System MUST allow authorized users to dispose or liquidate an active fixed asset in an open period, transitioning its status to disposed, recording disposal date, reason, and optional proceeds/VAT, and posting a balanced derecognition voucher (`211`/`213`, `214`, `811`, and optional `111`/`112`/`131`, `711`, `3331`).
- **FR-005**: System MUST exclude disposed fixed assets from all subsequent periodic depreciation calculations and reject duplicate disposal attempts on already-disposed assets.
- **FR-006**: System MUST support multi-currency customer receipts (`131`) and supplier payments (`331`) with explicit currency code, foreign-currency amount, and settlement exchange rate, while preserving exact decimal arithmetic in both foreign currency and VND.
- **FR-007**: System MUST automatically compute and book realized FX gain (`515`) or realized FX loss (`635`) when settling foreign-currency open invoices whose booked exchange rate differs from the settlement exchange rate, proportional to the settled foreign-currency amount.
- **FR-008**: System MUST enforce idempotency across asset disposal and multi-currency settlement operations (returning the prior result on identical retries and rejecting payload mismatches on the same key) and enforce period-lock checks on the transaction posting date.
- **FR-009**: System MUST record an immutable audit trail entry for every subledger void, fixed asset disposal, and multi-currency settlement within the same atomic unit of work.

### Key Entities *(include if feature involves data)*

- **Contra Subledger Reversal**: Linked offsetting inventory movement or project-cost entry paired 1-to-1 with a `FULL_REVERSAL` voucher to nullify original operational and GL effects non-destructively.
- **Fixed Asset Disposal Record**: Lifecycle termination event for a fixed asset capturing disposal date, reason, derecognized cost, accumulated depreciation, net book value, optional proceeds/VAT, linked settlement voucher, and idempotency key.
- **Multi-Currency Settlement Allocation**: Link between a foreign-currency receipt/payment and one or more open foreign-currency invoices, tracking settled foreign amount, invoice booked rate, settlement rate, and realized FX variance (`515`/`635`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of voided inventory and project WIP vouchers maintain exact zero difference (`0.0000`) between General Ledger balances (`156`, `154`) and their respective subledgers.
- **SC-002**: 100% of fixed asset disposals clear historical cost and accumulated depreciation to zero for the asset, produce balanced GL vouchers (`SUM(debit) == SUM(credit)`), and incur zero further depreciation in subsequent periods.
- **SC-003**: 100% of full foreign-currency invoice settlements at differing exchange rates leave zero residual balance (`0.0000`) in both foreign currency and VND on the settled invoice while accurately booking the exact realized FX variance to `515` or `635`.
- **SC-004**: Repeated submissions with identical idempotency keys produce zero duplicate vouchers, movements, or asset disposals, and 100% of closed-period or negative-stock void attempts are rejected before mutating state.

## Assumptions

- **A-001 (Vietnamese Statutory Standards)**: Account mappings follow Circular 99/2025/TT-BTC and Circular 133/2016/TT-BTC (`211`/`213` Fixed Assets, `214` Accumulated Depreciation, `811` Other Expenses, `711` Other Income, `3331` Output VAT, `515` Financial Income, `635` Financial Expenses, `154` WIP, `156` Merchandise Inventory).
- **A-002 (Asset Disposal Depreciation Cutoff)**: Disposal uses the asset's current accumulated depreciation and net book value as recorded at the time of disposal; if partial-month depreciation is desired prior to disposal, the accountant runs period depreciation before posting disposal.
- **A-003 (Default Functional Currency)**: Functional reporting currency remains VND; VND-only settlements continue to operate unchanged without requiring exchange rates.
- **A-004 (Scope)**: Backend core logic, persistence, and API contracts are in scope; frontend UI screens and deployment/packaging infrastructure are out of scope for this specification.
