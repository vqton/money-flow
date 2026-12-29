# Feature Specification: Resolve Demo & Statutory Bugs

**Feature Branch**: `010-resolve-demo-bugs`
**Created**: 2026-12-29
**Status**: Draft
**Input**: User description: "read @[d:\money-flow\docs\demo\BUGS.md] , use /speckit-specify to resolve all"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Support TT133 Sales Returns & Core Book Visibility (Priority: P1)

As an accountant operating under either Circular 99/2025 (`TT99_2025`) or Circular 133/2016 (`TT133_2016`), I need sales returns to post to the regime-appropriate revenue reduction account, and I need the General Ledger, Purchases, and Audit Log screens to display all posted records for the active company and period.

**Why this priority**: These four issues (`BUGS.md` #4, #5, #6, #7) block core statutory accounting workflows (sales returns on TT133 companies) or hide already-posted accounting, procurement, and audit records from users.

**Independent Test**: Can be verified by posting a sales return on a `TT133_2016` company (succeeds with `5111` instead of failing on missing `521`), and opening General Ledger, Purchases, and Audit Log for a seeded `TT99_2025` company where all posted transactions and audit entries appear and match Trial Balance totals.

**Acceptance Scenarios**:

1. **Given** an active client company configured with `TT133_2016`, **When** a user posts a sales return, **Then** the system debits account `5111` (revenue reduction) rather than `521` and succeeds with a balanced voucher, while `TT99_2025` companies continue using `521`.
2. **Given** a client company with posted transactions in a period, **When** a user opens the General Ledger screen, **Then** the account selector includes all active posting accounts from the company's chart of accounts and displays the period's opening balance, movements, and closing balance matching the Trial Balance.
3. **Given** a client company with posted purchase invoices or purchase returns, **When** a user opens the Purchases screen, **Then** all procurement vouchers for the active company are listed with supplier, date, and totals.
4. **Given** a client company with posted vouchers and state-changing actions, **When** a user opens the Audit Log screen for that period, **Then** all recorded audit events are displayed without showing an erroneous empty state.

---

### User Story 2 - Statutory Policy Enforcement & Non-Destructive Payroll Adjustment (Priority: P2)

As a chief accountant, I need temporary reduced VAT rates (`VAT_REDUCED_RATE`) to be governed by effective-dated policy rules and I need a non-destructive way to record payroll adjustment runs when an earlier immutable payroll run used outdated statutory rules.

**Why this priority**: Addresses `BUGS.md` #1 and #2 so statutory tax/payroll calculations remain compliant across law changes without mutating historical posted payroll runs.

**Independent Test**: Can be verified by attempting an 8% VAT transaction inside vs. outside the active `VAT_REDUCED_RATE` effective window, and by posting a non-destructive payroll adjustment run for a period that already has an original `payroll_runs` record while leaving the original run intact.

**Acceptance Scenarios**:

1. **Given** an effective-dated `VAT_REDUCED_RATE` policy (`8%` valid through `2026-12-31`), **When** a user records a sale or purchase with `8%` VAT on a date within the window, **Then** it succeeds; **When** recorded on a date with no active reduced-rate policy, **Then** the system rejects it with a clear validation error.
2. **Given** a period that already has an immutable posted payroll run, **When** an authorized user submits a non-destructive payroll adjustment/supplemental run for differences, **Then** the original payroll run remains unchanged, a separate adjustment record and balanced GL voucher are created, and duplicate replays remain idempotent.

---

### User Story 3 - Construction/Services Navigation & Cash Flow Report Wiring (Priority: P2)

As an accounting user, I need access to Construction Projects, Service Contracts, and the Cash Flow Statement (`B 03-DN`) directly from the main navigation and Reports workspace.

**Why this priority**: Resolves `BUGS.md` #8 and #10 so existing backend capabilities and seeded demo data are reachable in the UI.

**Independent Test**: Can be verified by navigating from the sidebar to Construction Projects (viewing `DA-2026-01` and its WIP `154` summary) and Service Contracts (`HD-DV-2026-01`), and opening the Cash Flow tab in Reports (`B 03-DN`) to view populated cash flow lines.

**Acceptance Scenarios**:

1. **Given** a company with construction projects and service contracts, **When** a user opens the navigation menu, **Then** Construction & Services pages are accessible and display projects, WIP costs (`154`), and service contracts.
2. **Given** a company with cash/bank receipts and payments in a period, **When** a user selects the Cash Flow tab in Financial Reports, **Then** the system renders the real Cash Flow Statement (`B 03-DN`) instead of a placeholder message.

---

### User Story 4 - Responsive Dashboard Layout & Seeder Integrity (Priority: P3)

As a desktop user at `1280x800` resolution, I need Dashboard KPI cards and the top header to display numbers and user labels without clipping or overflow; and as a maintainer, I need the standalone CLI demo company seeder to respect application validation flows rather than bypassing them with raw SQL inserts.

**Why this priority**: Resolves `BUGS.md` #9 and #3 for clean visual presentation on standard laptops and consistent data-creation hygiene.

**Independent Test**: Can be verified by viewing the Dashboard at `1280x800` with multi-billion VND KPI figures (zero horizontal overflow or clipped user label) and running the CLI demo company seeder end-to-end with all accounting invariants passing.

**Acceptance Scenarios**:

1. **Given** a `1280x800` viewport and multi-billion VND KPI balances, **When** the Dashboard renders, **Then** all KPI numbers fit within their card bounds and the header user role label is neither clipped nor awkwardly wrapped.
2. **Given** a local development database, **When** the CLI demo company seeder runs, **Then** business transactions are created through validated application service/API paths rather than raw SQL table inserts.

---

### Edge Cases

- What happens when a `TT133_2016` company posts a sales return and the `5111` account is inactive or missing? The system must reject with a clear validation error before writing any partial ledger or inventory entries.
- What happens when a user switches periods or selects a parent vs. leaf account in the General Ledger? The selector must only offer valid posting accounts or aggregate cleanly without falsely claiming zero activity when leaf accounts have postings.
- What happens if a payroll adjustment run is submitted twice with the same idempotency key or for a closed period? Replays with the same key return the existing adjustment without duplicating entries; closed periods reject new adjustments.
- What happens if no `VAT_REDUCED_RATE` policy row covers a transaction's posting date? Standard statutory tiers (`0%`, `5%`, `10%`, `KCT`) remain valid, while `8%` is rejected with a date-aware policy error.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST route sales return revenue-reduction debits to account `521` for `TT99_2025` companies and to account `5111` for `TT133_2016` companies based on the active client's accounting regime.
- **FR-002**: General Ledger view MUST populate its account selector from the active client's chart of accounts and display all posted debit/credit movements and running balances matching the Trial Balance for the selected period.
- **FR-003**: Purchases view MUST list all posted purchase invoices and purchase returns for the active client without showing a false empty state when procurement records exist.
- **FR-004**: Audit Log view MUST display recorded audit events for the active client and selected period, and core state-changing workflows MUST ensure audit entries are visible through the Audit Log query.
- **FR-005**: System MUST preserve immutability of existing `payroll_runs` records while providing an idempotent, non-destructive payroll adjustment mechanism to record statutory difference postings in an open period.
- **FR-006**: System MUST validate reduced VAT (`8%`) transactions against the effective-dated `VAT_REDUCED_RATE` policy parameter as of the transaction's posting date.
- **FR-007**: Application navigation MUST expose Construction Projects (including WIP costs and `154` summary) and Service Contracts views connected to real data.
- **FR-008**: Financial Reports workspace MUST replace the Cash Flow placeholder tab with the live Cash Flow Statement (`B 03-DN`) report.
- **FR-009**: Dashboard KPI cards and top application header MUST render multi-billion VND values and user identity labels cleanly at `1280x800` without horizontal overflow or text clipping.
- **FR-010**: Standalone CLI demo company seeder MUST post business transactions through validated application service/API logic rather than bypassing invariants via direct SQL table inserts.

### Key Entities

- **Sales Return**: Reversal of sold goods and revenue; linked to customer, inventory movement, and regime-specific revenue reduction account (`521` or `5111`).
- **General Ledger Entry**: Account-level debit/credit posting within an accounting period, reconciling with Trial Balance totals.
- **Payroll Adjustment Run**: Immutable, idempotent delta payroll record linked to an original period and balanced GL adjustment voucher.
- **Statutory Policy Parameter (`VAT_REDUCED_RATE`)**: Effective-dated tax rate rule governing eligibility of reduced VAT rates by posting date.
- **Construction Project & Service Contract**: Industry-specific cost (`154` WIP) and revenue tracking entities exposed in the client workspace.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `TT133_2016` demo company executes sales returns without error and passes 100% of `demo_gate` checks alongside `TT99_2025`.
- **SC-002**: General Ledger, Purchases, Audit Log, Construction/Services, and Cash Flow (`B 03-DN`) views all render non-empty, reconciled data on the `0000000099` demo dataset with 0 post-login HTTP 4xx/5xx errors.
- **SC-003**: Attempting an `8%` VAT transaction outside the active `VAT_REDUCED_RATE` effective window is rejected 100% of the time, while valid in-window `8%` transactions succeed.
- **SC-004**: Posting a payroll adjustment leaves the original `payroll_runs` row untouched and produces a balanced GL adjustment voucher (`SUM(debit) == SUM(credit)`).
- **SC-005**: At `1280x800` viewport width, 0 Dashboard KPI cards or header labels exhibit horizontal overflow or clipped text.
- **SC-006**: Running the CLI demo company seeder populates demo data through validated application paths and passes all ledger, subledger, and period-lock invariants.

## Assumptions

- `TT133_2016` uses `5111` for sales returns per Circular 133/2016/TT-BTC; no separate `521` account is added to TT133 COA.
- Payroll adjustments are modeled as supplemental/delta adjustment runs in an open period rather than mutating or deleting historical `payroll_runs` rows, preserving audit immutability under Law 88/2015/QH13.
- Standard VAT tiers (`0%`, `5%`, `10%`, `KCT`) remain unconditionally valid; only reduced `8%` VAT depends on `VAT_REDUCED_RATE` effective dates.
- All 10 items in `docs/demo/BUGS.md` are in scope for this single specification and will be broken into vertical implementation slices during planning.
