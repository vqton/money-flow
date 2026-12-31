# Feature Specification: Cash & Bank Hub Upgrade (MISA AMIS / Fast Business UX)

**Feature Branch**: `038-cash-bank-hub-upgrade`  
**Created**: 2026-12-31  
**Status**: Draft  
**Input**: User description: "Upgrade the Cash & Bank (Quỹ 111 / Ngân hàng 112) workspace based on the MISA AMIS and Fast Business fit analysis: KPI strip with date/account filters, a direct (non-debt) receipt/payment mode exposing the existing direct cash transaction capability, internal cash/bank transfers (111↔112, bank↔bank), and statutory Cash Book (S07-DN) / Bank Deposit Book (S08-DN) views with running balances. Bank statement reconciliation is deferred."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Cash & Bank Overview KPIs with Account/Date Filters (Priority: P1)

As an accountant, I want the Cash & Bank list to show summary KPIs (cash balance `111`, bank balance `112`, total receipts, total payments for the selected range) and let me filter by date range and account type so I can see liquidity at a glance without scanning vouchers.

**Why this priority**: Immediate visibility of cash position is the primary daily need in MISA AMIS and Fast Business; the current list is a raw table only.

**Independent Test**: Can be tested independently by loading the Cash & Bank list with mixed `111`/`112` transactions, verifying KPI totals reconcile to the listed rows, and confirming filters narrow both rows and KPIs.

**Acceptance Scenarios**:

1. **Given** posted cash and bank transactions in a date range, **When** the accountant opens the Cash & Bank list, **Then** four KPI cards display Cash Balance (`111`), Bank Balance (`112`), Total Receipts, and Total Payments, each computed with exact decimal arithmetic.
2. **Given** the list, **When** the accountant selects a date range and an account filter (`Tất cả`, `Tiền mặt 111`, `Tiền gửi NH 112`), **Then** both the table rows and the receipt/payment KPIs reflect only the filtered data.
3. **Given** the backend fails to load transactions, **When** the page renders, **Then** an error notice is shown instead of empty/zero KPIs.

---

### User Story 2 - Direct Receipt/Payment Without Subledger (Priority: P1)

As an accountant recording non-debt cash movements (office supplies, bank fees, tax payments, other income), I want a "Thu/Chi trực tiếp" mode on the Cash & Bank form that selects cash or bank, an offsetting expense/income account, optional input/output VAT, and optional e-invoice reference, so I do not need a manual journal voucher.

**Why this priority**: The backend capability already exists but is not reachable from the UI; SME accountants use direct receipts/payments daily.

**Independent Test**: Can be tested independently by posting a direct payment with VAT (e.g., `642` + `1331` from `1121`) and verifying a balanced posted voucher, idempotent replay, and period-lock rejection.

**Acceptance Scenarios**:

1. **Given** the Cash & Bank form, **When** the accountant switches to direct mode, selects Bank Out, account `642`, amount `3,000,000`, VAT 10%, and submits, **Then** a balanced voucher (`Dr 642`, `Dr 1331`, `Cr 1121`) is posted and appears in the list.
2. **Given** a posting date in a closed period, **When** the accountant submits, **Then** the system blocks the posting with a period-closed message.
3. **Given** the same idempotency key submitted twice, **When** the second request arrives, **Then** the original voucher is returned without a duplicate.

---

### User Story 3 - Internal Cash/Bank Transfer (Priority: P1)

As an accountant, I want a dedicated internal transfer form to move money between cash `111` and bank `112` (deposit/withdraw) or between two bank accounts, posting a balanced voucher with no subledger impact.

**Why this priority**: Depositing cash to the bank and withdrawing cash from the bank are frequent SME operations not covered by receipt/payment forms.

**Independent Test**: Can be tested independently by transferring `100,000,000` from cash to a bank account and verifying `Dr 1121 / Cr 1111`, idempotency, period lock, and same-account rejection.

**Acceptance Scenarios**:

1. **Given** a cash account and a bank account, **When** the accountant records a `100,000,000` deposit, **Then** a posted voucher debits the bank account and credits the cash account.
2. **Given** the source and destination accounts are identical, **When** the accountant submits, **Then** the system rejects the transfer with a clear validation message.
3. **Given** a transfer amount `<= 0`, **When** submitted, **Then** the system rejects it.

---

### User Story 4 - Statutory Cash Book (S07-DN) & Bank Deposit Book (S08-DN) (Priority: P2)

As an accountant preparing statutory books, I want a Cash Book and a Bank Deposit Book view with opening balance, per-voucher receipts/payments, running balance, and closing balance for a selected period and account, with print support.

**Why this priority**: Required by Circular 99/2025/TT-BTC / Circular 133/2016/TT-BTC for handing over books to clients or auditors.

**Independent Test**: Can be tested independently by selecting a period and account and verifying opening + receipts - payments equals closing, with a running balance per row.

**Acceptance Scenarios**:

1. **Given** a period and cash account `1111`, **When** the accountant opens the Cash Book, **Then** it lists opening balance, each posted voucher with receipt/payment amounts and running balance, and closing balance.
2. **Given** a bank account `1121`, **When** the accountant opens the Bank Deposit Book, **Then** it shows the same structure scoped to that bank account.

---

### Edge Cases

- What happens when a transfer or direct transaction is in a foreign currency? Out of scope; this phase supports VND only and rejects non-VND with a clear notice.
- What happens when the user switches client company with the hub open? All filters, forms, and KPIs reset to the active client with no cross-client leakage.
- What happens when a posted voucher is later voided? Voided/reversed pairs net to zero in books and KPIs, consistent with the reversal invariant.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The Cash & Bank list MUST display KPI cards (Cash Balance `111`, Bank Balance `112`, Total Receipts, Total Payments) computed with exact decimal arithmetic and a date-range + account-type filter that applies to both rows and receipt/payment KPIs.
- **FR-002**: The Cash & Bank form MUST offer a direct receipt/payment mode that posts through the existing direct cash transaction capability, supporting cash or bank, offset account, optional VAT, optional e-invoice reference, idempotency, and period-lock enforcement.
- **FR-003**: The system MUST provide an internal transfer capability posting a balanced voucher (debit destination, credit source) between cash/bank accounts, rejecting identical accounts, non-positive amounts, and closed periods, with idempotent replay.
- **FR-004**: The system MUST provide a Cash Book and Bank Deposit Book view for a period and account showing opening balance, voucher lines with running balance, and closing balance, with print support.
- **FR-005**: Every new mutation MUST record an audit trail atomically with the posting and derive the actor from the server session.

### Key Entities

- **Cash/Bank Transaction (`Giao dịch quỹ/NH`)**: A posted voucher touching cash (`111*`) or bank (`112*`) accounts, classified as receipt or payment.
- **Internal Transfer (`Chuyển tiền nội bộ`)**: A posted voucher moving funds between two cash/bank accounts with no partner subledger effect.
- **Cash Book Entry (`Dòng sổ quỹ`)**: A per-voucher row with receipt, payment, and running balance for a selected account and period.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can see cash and bank balances and period receipts/payments within 5 seconds of opening the hub.
- **SC-002**: A direct receipt/payment or internal transfer can be recorded in under 1 minute with no manual journal entry.
- **SC-003**: 100% of Cash Book / Bank Book closing balances reconcile to the General Ledger balance of the selected account.
- **SC-004**: Switching client companies resets all hub state with zero cross-client data leakage.

## Assumptions

- Existing Receipt/Payment against customer/supplier debt flows (`AR_RECEIPT` / `AP_PAYMENT`) remain unchanged.
- Foreign-currency cash/bank movements and bank statement reconciliation (auto-match / bank feed) are out of scope and deferred.
- Cash/bank account codes follow the active regime chart (`1111`, `1121`, etc.), resolved from the client's active detail accounts.
