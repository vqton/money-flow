# Feature Specification: Regime-Aware Statutory Reports, Tax Finalization XML, and Verifiable Backup Core

**Feature Branch**: `012-regime-reports-and-backup`  
**Created**: 2026-12-29  
**Status**: Draft  
**Input**: User description: "/speckit-specify Option 4+5 (Regime-aware TT133/TT99 statutory reports & HTKK 03/TNDN + 05/QTT-TNCN XML, plus verifiable client backup/restore with SHA-256 checksum & audit trail)"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Regime-Aware Financial Statements & HTKK BCTC XML (Priority: P1)

As an Accountant serving both large/general enterprises (Circular 99/2025/TT-BTC) and SMEs (Circular 133/2016/TT-BTC), I want financial statements and the HTKK BCTC XML export to automatically adapt to the client's configured accounting regime so that SME clients submit valid `B01a-DNN` / `B02-DNN` / `BCTC_TT133` filings instead of `B 01-DN` / `BCTC_TT99`.

**Why this priority**: Submitting a `TT99_2025` form code or `521` sales-deduction structure for a `TT133_2016` SME client causes immediate rejection on the General Department of Taxation (GDT/HTKK) portal.

**Independent Test**: Onboard a `TT133_2016` client and a `TT99_2025` client with balanced vouchers, generate the financial position statement, income statement, and HTKK BCTC XML for both, and verify `TT133_2016` outputs `B01a-DNN` / `BCTC_TT133` with balanced assets = liabilities + equity while `TT99_2025` preserves `B 01-DN` / `BCTC_TT99`.

**Acceptance Scenarios**:

1. **Given** an active client configured with regime `TT133_2016`, **When** an accountant generates the Statement of Financial Position or exports HTKK BCTC XML, **Then** the system emits regime-specific form identifiers (`B01a-DNN`, `BCTC_TT133`), maps SME accounts accurately, and enforces Assets = Liabilities + Equity equilibrium.
2. **Given** an active client configured with regime `TT99_2025`, **When** an accountant generates financial statements or exports HTKK BCTC XML, **Then** the system continues emitting `B 01-DN` / `B 02-DN` / `BCTC_TT99` with `521` sales deductions separated from gross revenue `511`.
3. **Given** an unbalanced ledger state, **When** an accountant requests HTKK BCTC XML export under either regime, **Then** the system rejects the export with a clear validation error rather than producing invalid tax XML.

---

### User Story 2 - Annual CIT (`03/TNDN`) & PIT Finalization (`05/QTT-TNCN`) HTKK XML Export (Priority: P2)

As a Chief Accountant, I want to export annual Corporate Income Tax (`03/TNDN`) and Personal Income Tax finalization (`05/QTT-TNCN`) XML files conforming to HTKK structure so that year-end statutory tax filings are generated directly from posted ledger and payroll data without manual re-keying.

**Why this priority**: Year-end CIT and PIT finalizations are mandatory annual filings for every Vietnamese company; manual transcription from accounting ledgers into HTKK is error-prone and slows down year-end close.

**Independent Test**: Post revenue/expense/CIT provision entries and payroll runs across periods in a fiscal year, export `03/TNDN` and `05/QTT-TNCN` XML for that year, and verify valid XML structure, taxpayer MST, tax year, and exact arithmetic matching posted `8211`/`3334` and payroll `3335` totals.

**Acceptance Scenarios**:

1. **Given** posted revenue, expense, and CIT provision (`8211`/`3334`) entries for a fiscal year, **When** an authorized accountant requests the `03/TNDN` XML export for that year, **Then** the system produces well-formed HTKK `03/TNDN` XML containing taxpayer MST, tax year, accounting profit before tax, taxable income, applied CIT rate, and CIT payable.
2. **Given** posted payroll runs (and any payroll adjustments) within a calendar year, **When** an authorized accountant requests the `05/QTT-TNCN` XML export for that year, **Then** the system produces well-formed HTKK `05/QTT-TNCN` XML summarizing total employees, gross taxable income, insurance and family deductions, and total PIT withheld (`3335`).
3. **Given** an invalid tax year or missing taxpayer profile fields (such as legal name or MST), **When** an export is requested, **Then** the system rejects the request with a clear validation error.

---

### User Story 3 - Verifiable Client Backup Snapshot, Checksum Manifest & Safe Restore (Priority: P3)

As a Firm Administrator, I want to export a verifiable backup snapshot of a client's accounting records with a cryptographic SHA-256 manifest, verify snapshot integrity, and restore a client snapshot safely so that the firm satisfies Law 88/2015/QH13 10-year archival and disaster-recovery requirements.

**Why this priority**: Accounting firms must guarantee data survivability and tamper detection over 10-year statutory retention periods; ad-hoc database dumps without tenant-level verification risk silent corruption or cross-client overwrite.

**Independent Test**: Create a backup snapshot for an active client, verify its manifest and SHA-256 checksum pass validation, tamper with a byte and confirm verification rejects it, and restore a valid snapshot while confirming audit trail logging and cross-client MST mismatch rejection.

**Acceptance Scenarios**:

1. **Given** an active client company with posted accounting records, **When** a firm administrator initiates a client backup export, **Then** the system produces a portable snapshot bundle accompanied by a manifest containing client MST, regime, creation timestamp, table/record counts, and a SHA-256 checksum, and logs a `BACKUP` audit event.
2. **Given** a previously exported client backup snapshot and its manifest, **When** a firm administrator runs integrity verification, **Then** the system recomputes the SHA-256 checksum and reports valid only if the payload matches bit-for-bit.
3. **Given** a backup snapshot whose MST does not match the target client or whose checksum fails verification, **When** a restore is attempted, **Then** the system rejects the restore without altering any existing client data.

---

### Edge Cases

- What happens when `03/TNDN` is exported for a year with an accounting loss (`profit_before_tax <= 0`)? Taxable income and CIT payable MUST report `0` (never negative tax).
- What happens when `05/QTT-TNCN` is exported for a year with zero payroll runs? The system MUST still produce a valid zero-filing XML envelope rather than crashing.
- What happens when a non-admin staff accountant attempts to export or restore a client backup? Role-based access control MUST reject unauthorized roles.
- What happens when a backup restore is attempted for a client whose active accounting period or existing posted ledger conflicts with non-destructive rules? Restore MUST only be permitted into a designated recovery/empty-ledger target or explicit administrative restore workflow without silently bypassing audit logging.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST inspect the active client's accounting regime (`TT99_2025` vs `TT133_2016`) when generating financial statements and HTKK BCTC XML, emitting `B01a-DNN` / `BCTC_TT133` for `TT133_2016` and `B 01-DN` / `BCTC_TT99` for `TT99_2025`.
- **FR-002**: System MUST enforce strict Balance Sheet equilibrium (`Assets == Liabilities + Equity`) before returning HTKK BCTC XML under both `TT99_2025` and `TT133_2016`.
- **FR-003**: System MUST provide an HTKK `03/TNDN` annual CIT finalization XML export derived from posted fiscal-year ledger balances (`8211`/`3334` and P&L accounts) using exact decimal arithmetic and XML text escaping.
- **FR-004**: System MUST provide an HTKK `05/QTT-TNCN` annual PIT finalization XML export derived from posted payroll runs and payroll adjustments within the requested calendar year.
- **FR-005**: System MUST allow authorized firm administrators to export a client-scoped backup snapshot with a manifest containing client MST, regime, record counts, timestamp, and SHA-256 integrity checksum.
- **FR-006**: System MUST provide a backup integrity verification capability and reject any restore attempt when the SHA-256 checksum fails or when the snapshot's MST does not match the target client.
- **FR-007**: System MUST record an immutable audit trail entry for backup creation and restore operations.

### Key Entities *(include if feature involves data)*

- **Regime Financial Report**: Statutory Balance Sheet / Income Statement / BCTC XML output parameterized by client accounting regime (`TT99_2025` or `TT133_2016`).
- **Annual Tax Finalization Package**: Structured `03/TNDN` (CIT) or `05/QTT-TNCN` (PIT) XML document tied to a client MST and tax year.
- **Client Backup Snapshot & Manifest**: Self-contained client accounting archive paired with metadata (`company_id`, `regime_code`, `created_at`, `row_counts`, `sha256_checksum`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of `TT133_2016` clients generate `B01a-DNN` / `BCTC_TT133` financial reports and XML with Assets = Liabilities + Equity (`0.0000` difference), while 100% of `TT99_2025` clients preserve `B 01-DN` / `BCTC_TT99` output.
- **SC-002**: `03/TNDN` and `05/QTT-TNCN` XML exports produce well-formed XML whose summary totals reconcile `100%` (`0.0000` difference) with posted `8211`/`3334` and `3335` ledger/payroll balances.
- **SC-003**: 100% of valid client backup snapshots pass SHA-256 verification and restore cleanly into a target client, while 100% of tampered or cross-MST snapshots are rejected before mutating data.

## Assumptions

- **A-001 (TT133 Statutory Scope)**: For MVP regime support under `TT133_2016`, the primary Balance Sheet form is `B01a-DNN` (standard SME going-concern balance sheet) and Income Statement is `B02-DNN`.
- **A-002 (Tax Year Convention)**: `05/QTT-TNCN` always covers calendar year `01/01`–`12/31` per Vietnamese PIT law; `03/TNDN` covers the requested fiscal year.
- **A-003 (Backup Scope)**: Backup/restore operates at the client-company level (`company_id`) using portable JSON/structured snapshots or database-independent archives so on-premises Windows and Linux hosts do not depend on external CLI binaries being installed in `PATH`.
- **A-004 (Scope)**: Backend core logic, persistence, and API/CLI contracts are in scope; frontend UI screens are out of scope.
