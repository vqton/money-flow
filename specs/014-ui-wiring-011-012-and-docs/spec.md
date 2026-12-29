# Feature Specification: Frontend Wiring for Subledger Completeness, Regime Reports, Backup Ops, and Documentation Sync

**Feature Branch**: `014-ui-wiring-011-012-and-docs`  
**Created**: 2026-12-29  
**Status**: Draft  
**Input**: User description: "/speckit-specify 2+3"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fixed Asset Disposal & Liquidation Workflow (Priority: P1)

As an Accountant, I want to dispose of or liquidate an active fixed asset directly from the Fixed Assets workspace and view the disposal history so that retired or sold assets stop accruing monthly depreciation and their derecognition vouchers are traceable in the UI.

**Why this priority**: Fixed asset disposal is already enforced by the accounting engine, but accountants currently have no UI workflow to trigger a disposal, enter sale proceeds and VAT, or inspect historical disposals.

**Independent Test**: Open the Fixed Assets workspace, select an active asset, submit a disposal with disposal date, reason, optional proceeds, VAT tier, and settlement method, and verify the asset transitions to disposed status, the disposal appears in the disposal history list, and closed-period or invalid inputs show clear error messages.

**Acceptance Scenarios**:

1. **Given** an active fixed asset in an open accounting period, **When** an accountant opens the disposal action, enters a disposal date, reason, and zero proceeds (liquidation/scrapping), and confirms, **Then** the asset is marked disposed, the disposal record appears in the disposal history with net book value and linked voucher reference, and subsequent disposal actions on that asset are disabled.
2. **Given** an active fixed asset disposed of via sale with positive proceeds, **When** the accountant enters proceeds amount (stored as an exact decimal string), selects an applicable VAT tier and settlement method (`CASH`, `BANK`, or `RECEIVABLE`), and submits, **Then** the system records the sale disposal with calculated VAT and links the resulting accounting voucher.
3. **Given** a disposal date inside a closed accounting period or an API validation error, **When** the accountant attempts to submit the disposal, **Then** the form prevents or reports the rejection clearly without losing entered form state.

---

### User Story 2 - Multi-Currency AR/AP Settlement & Realized FX Workflow (Priority: P2)

As an Accountant, I want to select a foreign currency and settlement exchange rate when recording customer receipts or supplier payments against open foreign-currency invoices so that foreign-currency receivables (`131`) and payables (`331`) clear cleanly and realized FX gains or losses are handled transparently.

**Why this priority**: Foreign-currency trading and service companies need a way in the Cash & Bank receipt/payment form to specify settlement currency and exchange rate when allocating against non-VND open invoices.

**Independent Test**: Open the Cash/Bank receipt or payment form, choose a foreign currency (e.g., USD) and settlement exchange rate, allocate against an open foreign-currency invoice in the same currency, submit, and verify the posted settlement clears the invoice balance without floating-point rounding drift.

**Acceptance Scenarios**:

1. **Given** an open foreign-currency customer or supplier invoice, **When** an accountant creates a receipt or payment in that currency and enters the settlement exchange rate as a decimal string, **Then** the form displays open invoices matching that currency, allows allocation, and posts the settlement cleanly.
2. **Given** a settlement currency that differs from VND without a positive exchange rate, **When** the accountant attempts to submit, **Then** validation blocks submission with a clear message requiring a valid positive exchange rate.
3. **Given** a failed master-data or open-invoice lookup, **When** the form loads, **Then** an error alert is shown rather than silently falling back to empty or sample data.

---

### User Story 3 - Regime-Aware Statutory Reports & Annual Tax Finalization XML Exports (Priority: P3)

As a Chief Accountant, I want the Financial Statements and Tax Declarations screens to reflect the active client's accounting regime (`TT133/2016` vs `TT99/2025`) and let me export annual CIT (`03/TNDN`) and PIT (`05/QTT-TNCN`) HTKK XML files directly from the UI so that year-end statutory filings can be completed without external scripts.

**Why this priority**: Both `TT133_2016` and `TT99_2025` reports and annual `03/TNDN` / `05/QTT-TNCN` XML generators exist in the backend; exposing them in the reporting UI completes the statutory filing loop for accountants.

**Independent Test**: Switch between a `TT99_2025` client and a `TT133_2016` client in the Financial Statements screen to verify regime-appropriate form titles/badges (`B 01-DN`/`B 02-DN` vs `B01a-DNN`/`B02-DNN`) and export `03/TNDN` and `05/QTT-TNCN` XML files for a selected tax year.

**Acceptance Scenarios**:

1. **Given** an active `TT133_2016` SME client, **When** an accountant views Financial Statements, **Then** the screen displays the Circular 133 form identifiers (`B01a-DNN`, `B02-DNN`) and allows downloading the matching HTKK BCTC XML.
2. **Given** an active client with posted fiscal-year data, **When** an authorized accountant selects a tax year and triggers `03/TNDN` (CIT) or `05/QTT-TNCN` (PIT) XML export, **Then** the browser downloads the UTF-8 XML file named with the client Tax Code and tax year, or displays a clear error alert if validation fails.

---

### User Story 4 - Administrator Client Backup, Verification & Restore Workspace (Priority: P4)

As a Firm Administrator, I want an administrative Client Backup & Recovery panel to download a verifiable client snapshot bundle, verify a snapshot's SHA-256 integrity, and safely restore a snapshot into an eligible empty client database so that 10-year archival and disaster recovery operations are self-service and auditable.

**Why this priority**: Statutory 10-year archival and tenant recovery require a guided admin interface with explicit confirmation and role protection rather than raw API calls.

**Independent Test**: Sign in as a Firm Administrator, export a client backup JSON bundle, upload or paste it into the integrity verification action to confirm valid checksum/MST status, and verify non-admin users cannot access or execute backup/restore actions.

**Acceptance Scenarios**:

1. **Given** an authenticated Firm Administrator with an active client selected, **When** the administrator triggers a backup export, **Then** the system downloads a portable snapshot bundle and displays its manifest summary (client Tax Code, regime, record counts, and SHA-256 checksum).
2. **Given** an uploaded or selected snapshot bundle, **When** the administrator runs integrity verification, **Then** the system reports whether the SHA-256 checksum and target client match, and disables or rejects restore if verification fails.
3. **Given** a non-administrator user, **When** navigating the operations workspace, **Then** client backup and restore controls are hidden or inaccessible.

---

### User Story 5 - Project Documentation Sync & CI Pipeline Verification (Priority: P5)

As a Maintainer, I want the project README updated to reflect all delivered capabilities (subledger voids, asset disposal, multi-currency FX settlements, Circular 133/99 reports, annual `03/TNDN`/`05/QTT-TNCN` XML, client backup/restore, and header regime synchronization) and the remote CI workflow verified green so that documentation and build status match reality.

**Why this priority**: Keeping documentation and CI verification synchronized with delivered features prevents onboarding confusion and ensures regression safety before moving to production runtime hardening.

**Independent Test**: Inspect the updated project README for accurate coverage of delivered features and verification commands, and confirm the CI workflow status on the latest pushed commit passes without errors.

**Acceptance Scenarios**:

1. **Given** the completed `011`–`014` features, **When** a developer reads the project README, **Then** all implemented modules, statutory regimes, tax XML exports, and verification commands are accurately documented.
2. **Given** the latest commit pushed to the repository, **When** CI workflow status is checked, **Then** all automated checks pass.

---

### Edge Cases

- What happens when an accountant switches the active client company while viewing Financial Statements, Fixed Assets, Cash/Bank, or Backup Ops? All client-scoped queries and in-progress selection state MUST reset so stale data from the previous client never displays.
- What happens when a user enters non-numeric text, negative amounts, or more than 4 fractional digits in asset disposal proceeds or foreign-currency settlement fields? Exact decimal validation MUST reject invalid input before submission.
- What happens when an asset disposal or foreign-currency settlement request is retried after a transient network timeout? The UI MUST preserve the same idempotency key until submission succeeds, preventing duplicate postings.
- What happens when an administrator attempts to restore a backup bundle into a client database that already contains operational records? The UI MUST surface the server's clear non-destructive rejection message rather than failing silently.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Fixed Assets workspace MUST provide an asset disposal action for active assets supporting disposal date, reason, exact decimal proceeds, VAT tier, and settlement method, and MUST display a disposal history table showing original cost, accumulated depreciation, net book value, proceeds, VAT, and linked voucher.
- **FR-002**: Fixed Assets disposal UI MUST prevent disposal submission when the disposal date falls inside a closed accounting period and MUST disable disposal actions on already-disposed assets.
- **FR-003**: Cash & Bank receipt and payment forms MUST support selecting a transaction currency (`VND` or foreign currency) and positive decimal exchange rate, filtering/matching open AR/AP invoices in that currency, and preserving exact decimal string arithmetic without floating-point conversion.
- **FR-004**: Financial Statements workspace MUST display regime-specific report identifiers (`B01a-DNN` / `B02-DNN` for `TT133_2016`; `B 01-DN` / `B 02-DN` for `TT99_2025`) matching the active client's accounting regime.
- **FR-005**: Tax/Statutory reporting UI MUST allow authorized users to select a tax year and download annual `03/TNDN` (CIT) and `05/QTT-TNCN` (PIT) HTKK XML exports with clear error handling on validation failure.
- **FR-006**: Operations workspace MUST provide an Administrator-only Client Backup & Recovery section supporting snapshot download, SHA-256 integrity verification, and guarded snapshot restore with explicit confirmation.
- **FR-007**: All new and updated UI views MUST display explicit error alerts on query failure (never silent fallback sample arrays), derive permissions strictly from authenticated user profile attributes, and maintain idempotency keys per operation until success.
- **FR-008**: Project README MUST be updated to reflect delivered features through `014`, and remote CI pipeline status MUST be verified green after changes are pushed.

### Key Entities *(include if feature involves data)*

- **Fixed Asset Disposal Record**: Derecognition event linking an asset to its disposal date, reason, historical cost, accumulated depreciation, net book value, proceeds, VAT, and posting voucher.
- **Multi-Currency Settlement**: Receipt or payment in a foreign currency with a positive settlement exchange rate allocating against open foreign-currency receivables or payables.
- **Annual Tax Finalization Export**: Year-scoped HTKK XML filing (`03/TNDN` or `05/QTT-TNCN`) bound to a client Tax Code and tax year.
- **Client Backup Bundle**: Portable tenant snapshot paired with a SHA-256 integrity manifest containing Tax Code, accounting regime, timestamp, and table record counts.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can complete a fixed asset disposal with proceeds and VAT from the Fixed Assets workspace in under 1 minute with 100% of monetary fields validated as exact decimals.
- **SC-002**: Accountants can record a foreign-currency AR/AP settlement with explicit exchange rate and invoice allocation without any floating-point rounding drift.
- **SC-003**: `TT133_2016` and `TT99_2025` clients display matching statutory form codes and allow one-click download of BCTC, `03/TNDN`, and `05/QTT-TNCN` XML exports.
- **SC-004**: Firm Administrators can export, verify, and submit a restore for a client backup bundle with 100% of non-admin roles blocked from backup/restore actions.
- **SC-005**: All automated frontend behavioral tests (`renderToStaticMarkup` covering loading, success, empty, and error states), frontend production build, project documentation sync, and CI checks pass with zero errors.

## Assumptions

- All required backend endpoints, migrations, and OpenAPI definitions from `011-ledger-completeness-fx` and `012-regime-reports-and-backup` are already implemented and verified.
- Monetary inputs and totals continue using string-backed exact decimal validation rather than native floating-point numbers.
- Administrative backup/restore permissions are derived from the authenticated user's `is_system_admin` profile flag.
