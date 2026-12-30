# Feature Specification: Lập chứng từ Hybrid MISA AMIS + FAST Business UX

**Feature Branch**: `023-voucher-form-misa-fast-ux`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: Upgrade `frontend/src/pages/gl/VoucherFormPage.tsx` (`ACC-GL-002`) to the hybrid MISA AMIS 70/30 header + KPI strip + FAST Business separate Debit/Credit grid with COA leaf-only `<Select>` (`is_detail && is_active`), optional VAT e-invoice tab, date-aware period lock, and zero-float `BigInt` (`NUMERIC(18,4)`) totals.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Leaf-Only COA Dropdown & Hybrid 70/30 Voucher Layout (Priority: P1)

As an Accountant entering a general journal voucher (`Phiếu kế toán` / `Chứng từ nghiệp vụ khác`), I want `VoucherFormPage.tsx` to load active detail accounts (`is_detail && is_active`) from `GET /api/v1/accounting/accounts` into a searchable dropdown alongside a 70/30 header (`Diễn giải`, `Ngày hạch toán`, `Tổng tiền` KPI) and separate `Phát sinh Nợ` / `Phát sinh Có` lines.

**Why this priority**: Backend `020` rejects posting to summary parent accounts (`422 DETAIL_ACCOUNT_REQUIRED`); a leaf-filtered `<Select>` prevents accidental parent selection while preserving N-to-M Debit/Credit flexibility.

**Independent Test**: Render `VoucherFormPage` in Vitest (`renderToStaticMarkup`) with mocked accounts (`is_detail: true` vs `false`) and periods, verifying layout, `Tổng tiền` KPI, leaf-only options, and error `Alert` if accounts query fails.

**Acceptance Scenarios**:

1. **Given** an active client with seeded COA, **When** `VoucherFormPage` loads, **Then** the account selector lists only `is_active && is_detail` accounts (`1111`, `6422`, `335`, etc.) and excludes summary parents (`111`, `112`, `333`).
2. **Given** a `posting_date` in an open period, **When** entering >= 2 balanced lines (`SUM(Dr) == SUM(Cr) > 0`), **Then** `Chênh lệch: 0 đ` and `Ghi sổ chứng từ` / `Ghi sổ & Thêm mới` are enabled.

---

### User Story 2 - Date-Aware Period Lock, VAT Metadata Tab & Idempotency (Priority: P1)

As a Chief Accountant, I want `VoucherFormPage.tsx` to lock submission when `posting_date` falls in a `CLOSED` or `UNMATCHED` period, optionally capture VAT e-invoice metadata (`invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`), and rotate `idempotency_key` only on `onSuccess`.

**Acceptance Scenarios**:

1. **Given** a `posting_date` in a closed or unmatched period, **When** `resolvePostingPeriodStatus` evaluates it, **Then** a warning/error `Alert` renders and submit buttons are disabled.
2. **Given** a successful `POST /api/v1/accounting/vouchers` (`201` / `200` replay), **When** `onSuccess` fires, **Then** `idempotency_key` rotates; clicking `Ghi sổ & Thêm mới` resets lines for the next voucher, while `Ghi sổ chứng từ` navigates back or shows confirmation.

---

### User Story 3 - XML HĐĐT Import (`NĐ 123 / TT78`) via `POST /api/v1/trading/einvoice/parse` (Priority: P1)

As an Accountant, I want a **"Nạp từ XML HĐĐT"** upload action on `VoucherFormPage.tsx` (with `INPUT` / `OUTPUT` mode toggle) that parses the XML via `tradingApi.parseEInvoiceXml(mode, xml)`, warns if `duplicate_voucher_id` is present, auto-fills Tab 2 (`invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`), and pre-populates balanced `Dr / Cr` lines (`Dr Expense + Dr 1331 / Cr 331` for `INPUT`, or `Dr 131 / Cr 5111 + Cr 3331` for `OUTPUT`).

**Acceptance Scenarios**:

1. **Given** a valid Decree 123 XML file, **When** parsed via `POST /api/v1/trading/einvoice/parse`, **Then** Tab 2 VAT fields, `description`, and balanced `Dr`/`Cr` lines are auto-populated using exact decimal strings.
2. **Given** a duplicate invoice (`duplicate_voucher_id != null`), **When** parsed, **Then** a warning `Alert` shows the existing voucher number (`duplicate_voucher_number`) so the user does not double-book it.

---

### Edge Cases

- **Zero-float `BigInt` (`NUMERIC(18,4)`):** Reuse existing `parseDecimalScaled` and `formatScaledDecimal` (`scale = 4`); never use JS `number` floats for totals or `<Statistic formatter={(v) => String(v)}>`.
- **Precomputed `_rowKey` & no silent fallback:** All `<Table>` rows use precomputed `key` (`_rowKey`), and `accountsQuery` failure renders an `Alert` instead of hardcoded fallback accounts.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `VoucherFormPage.tsx` MUST fetch `setupApi.listAccounts` (`['accounting', 'accounts']`) and filter `<Select>` options to `is_active && is_detail`, surfacing an `Alert` on query error.
- **FR-002**: `VoucherFormPage.tsx` MUST render the 70/30 header (`Diễn giải`, `Mã định danh`, `Ngày hạch toán`, `Tổng tiền` KPI with `formatter={(v) => String(v)}`), date-aware period status tag/alert, and Tab 1 (`Hạch toán`) + Tab 2 (`Hóa đơn GTGT`).
- **FR-003**: `VoucherFormPage.tsx` MUST preserve `parseDecimalScaled`, `formatScaledDecimal`, `resolvePostingPeriodStatus`, and `idempotency_key` rotation strictly inside `onSuccess`.
- **FR-004**: `VoucherFormPage.test.tsx` MUST test loading/error/populated DOM states (`renderToStaticMarkup`), leaf-account filtering, and `resolvePostingPeriodStatus`.

## Success Criteria *(mandatory)*

- **SC-001**: `npm test` and `npm run build` in `frontend/` pass with 0 errors.
- **SC-002**: Live browser verification confirms leaf-only COA dropdown, zero-float equilibrium check, and `201 Created` voucher posting.
