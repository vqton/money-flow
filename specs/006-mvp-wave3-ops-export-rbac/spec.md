# Feature Specification: MVP Wave 3 — Statutory Printouts/Excel, Document Storage & RBAC

**Feature Branch**: `006-mvp-wave3-ops-export-rbac`

**Created**: 2026-12-28

**Status**: Draft

**Input**: User description: "MVP Wave 3: Statutory Printouts & Excel Export, Real Document Binary Upload/Download, Basic Role Separation (RBAC)"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Statutory Voucher Printouts & Excel Export (Priority: P1)

As a Vietnamese accountant, I want to print statutory vouchers (`Phiếu thu 01-TT`, `Phiếu chi 02-TT`, `Phiếu nhập kho 01-VT`, `Phiếu xuất kho 02-VT`) and export accounting books/financial statements (`Nhật ký chung S03a-DN`, `Sổ Cái S03b-DN`, `Sổ chi tiết công nợ 131/331`, `Thẻ kho S12-DN`, `Bảng cân đối TK`, `B 01-DN`, `B 02-DN`, `B 03-DN`) to Excel (`.xlsx`) and printable layout so I can hand over signed statutory packages to clients and tax auditors.

**Why this priority**: Tax audits and monthly client handovers in Vietnam legally require signed printed vouchers, statutory ledgers, and Excel workbooks.

**Independent Test**: Requesting Excel export for any supported book or statement returns a valid `.xlsx` workbook whose numeric cells match the on-screen/API `Decimal` totals to 0 VND discrepancy, and printing a voucher renders all mandatory TT 99/2025 fields (voucher number, date, counterparty, debit/credit lines, amount in words, signature blocks).

**Acceptance Scenarios**:

1. **Given** a posted voucher (cash receipt/payment, inventory receipt/issue, or journal voucher), **When** the accountant clicks Print, **Then** the system renders a clean A4/A5 statutory voucher template (`01-TT`, `02-TT`, `01-VT`, `02-VT`, or `Phiếu kế toán`) with Vietnamese amount-in-words (`Bằng chữ`) and 5 statutory signature lines.
2. **Given** a period with posted transactions, **When** the accountant exports `Nhật ký chung`, `Sổ Cái`, `Bảng cân đối TK`, `Công nợ 131/331`, `Thẻ kho`, or `B 01-DN`/`B 02-DN`/`B 03-DN` to Excel, **Then** the system downloads a `.xlsx` file with formatted headers, Vietnamese column names, and exact numeric values matching the period's GL/subledger data.

---

### User Story 2 - Real Document Binary Upload, Download & Preview (Priority: P1)

As an accounting firm staff member, I want to upload actual source files (PDF, XML, PNG/JPEG scans up to 10 MB) into the Document Repository and attach them to vouchers, then download or preview them later so the firm maintains a complete digital audit trail.

**Why this priority**: Currently only file metadata and SHA-256 hash are stored; firms cannot retrieve original invoices or bank slips during tax inspections.

**Independent Test**: Uploading a binary file stores it on the server filesystem scoped by `company_id`, computes/verifies its SHA-256 digest, persists metadata, and allows authenticated users with active client context to download the exact original bytes.

**Acceptance Scenarios**:

1. **Given** an authenticated user on an active client, **When** they upload a PDF/XML/image file (<= 10 MB) optionally linked to a voucher, **Then** the system stores the file safely outside the web root, computes its SHA-256 digest, records metadata in `documents` + `audit_logs`, and returns the created document record.
2. **Given** an existing uploaded document for the active client, **When** the user clicks Download/Preview, **Then** the system streams the stored file with its original filename and safe `Content-Type`.
3. **Given** a request to download a document belonging to a different client `MST`, **When** requested under another active client context, **Then** the system denies access (`404`).

---

### User Story 3 - Basic Role-Based Access Control (RBAC) (Priority: P1)

As an accounting firm owner (`ADMIN`), I want to assign fixed roles (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`) to firm staff and enforce permission boundaries so junior accountants cannot close/reopen periods, void/adjust posted vouchers, or manage firm users/settings.

**Why this priority**: Accounting service firms cannot onboard multiple staff onto production without separating preparer (`Kế toán viên`) from reviewer/approver (`Kế toán trưởng`) and administrator.

**Independent Test**: Attempting to close/reopen a period, void/adjust a voucher, or create/update users as `ACCOUNTANT` returns `403 Forbidden`, while `CHIEF_ACCOUNTANT` and `ADMIN` succeed within their allowed scopes.

**Acceptance Scenarios**:

1. **Given** a user with role `ACCOUNTANT`, **When** they attempt to close/reopen an accounting period, void/adjust a voucher, or access Firm Settings / User Management, **Then** the backend rejects the request with `403 Forbidden` and the UI hides or disables restricted actions based on `/api/v1/auth/me`.
2. **Given** a user with role `CHIEF_ACCOUNTANT`, **When** they close/reopen a period or void/adjust a voucher, **Then** the operation succeeds, while user-management endpoints remain restricted to `ADMIN`.
3. **Given** an `ADMIN` user, **When** they create a staff user or change a user's role in Firm Settings, **Then** the new role takes effect immediately on subsequent authenticated requests and is logged in `operational_audit_logs`.

---

### Edge Cases

- **Path Traversal & Dangerous Uploads**: Stored filenames MUST use server-generated UUID/SHA-256 storage keys (never client-supplied path segments); download MUST set `X-Content-Type-Options: nosniff` and safe `Content-Disposition`.
- **Self-Demotion / Last-Admin Guard**: System MUST block an `ADMIN` from disabling or demoting the last active `ADMIN` account (`422`).
- **Large Excel Exports**: Exporting a period with thousands of journal lines MUST stream or build in-memory cleanly without blocking the async runtime or floating-point rounding.
- **Zero-Data Print/Export**: Exporting an empty period MUST still produce a valid `.xlsx` workbook with headers and zero totals.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST provide `.xlsx` export endpoints (or client-verified exact-decimal workbook generation) for `Nhật ký chung (S03a-DN)`, `Sổ Cái (S03b-DN)`, `Bảng cân đối TK`, `Công nợ 131/331`, `Thẻ kho (S12-DN)`, `B 01-DN`, `B 02-DN`, and `B 03-DN`.
- **FR-002**: System MUST provide printable statutory voucher views (`01-TT`, `02-TT`, `01-VT`, `02-VT`, `Phiếu kế toán`) with Vietnamese amount-in-words and statutory signature blocks.
- **FR-003**: System MUST support binary file upload (PDF, XML, PNG, JPG/JPEG, XLSX up to 10 MB), server-side SHA-256 calculation, tenant-isolated storage, and authenticated download.
- **FR-004**: System MUST enforce 3 fixed roles (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`) in the control plane, expose `role` on `GET /api/v1/auth/me`, and enforce role guards on period close/reopen, voucher void/adjust, client provisioning/activation, and user management.
- **FR-005**: System MUST provide an `ADMIN`-only User Management UI & API (list users, create user, update role/active status) and persist Firm Settings (company name, backup directory, default regime) in the control plane instead of stubbed UI state.

### Key Entities

- **StoredDocument**: Existing `documents` record extended with `storage_key`, `content_type`, and `byte_size` pointing to tenant-scoped binary file storage.
- **ProviderUserRole**: Fixed enum (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`) stored on `provider_users`.
- **FirmSettings**: Persistent control-plane configuration record (`firm_name`, `backup_dir`, `default_regime`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can export `.xlsx` for all 8 statutory books/statements and print all 5 voucher types with 0 VND discrepancy vs GL.
- **SC-002**: Uploaded files up to 10 MB round-trip with identical SHA-256 checksums and strict cross-client isolation (`404` across clients).
- **SC-003**: `ACCOUNTANT` role receives `403` on 100% of restricted endpoints (period close/reopen, void/adjust, user management, firm settings).
- **SC-004**: `FirmSettingsPage.tsx` persists and reloads real control-plane settings across page refreshes.

## Assumptions

- Document binaries are stored on local on-premises disk (`DOCUMENT_STORAGE_DIR`, defaulting to `./data/documents`) organized by `{company_id}/{uuid}`, consistent with on-premises deployment.
- Existing `admin` / initial seeded user defaults to `ADMIN` role during migration so existing deployments never lock out administrators.
