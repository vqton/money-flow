# Feature Specification: Danh sách chứng từ Master-Detail (MISA AMIS + FAST Business)

**Feature Branch**: `024-voucher-list-master-detail`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: Add `GET /api/v1/accounting/vouchers/{id}` backend detail endpoint and upgrade `VoucherListPage.tsx` (`ACC-GL-001`) to a Master-Detail Split Grid (KPI Strip + Search/Date/Status Filter + Master Grid + 3-tab Bottom Detail Panel: `1. Hạch toán`, `2. Hóa đơn GTGT`, `3. Thông tin khác`).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Backend Voucher Detail Endpoint `GET /api/v1/accounting/vouchers/{id}` (Priority: P1)

As a frontend client or auditor, I want `GET /api/v1/accounting/vouchers/{id}` to return the full voucher header, VAT e-invoice metadata, reversal/correction linkage, and ordered `voucher_lines` joined with `chart_of_accounts.name_vi`.

**Independent Test**: Call `GET /api/v1/accounting/vouchers/{id}` on live PostgreSQL (and `404` on unknown ID, `401` when unauthenticated).

### User Story 2 - Master-Detail `Danh sách chứng từ` UI (`VoucherListPage.tsx`) (Priority: P1)

As an Accountant, I want `VoucherListPage.tsx` to display a KPI summary strip (`Tổng số`, `Đã ghi sổ`, `Đã đảo / Hủy`), search + date-range + status filters, and a bottom 3-tab Detail Panel (`1. Hạch toán`, `2. Hóa đơn GTGT`, `3. Thông tin khác`) synced to the selected row without leaving the page.

**Acceptance Scenarios**:

1. **Given** a list of vouchers, **When** clicking a voucher row, **Then** `GET /api/v1/accounting/vouchers/{id}` loads its `Nợ / Có` lines, `Hóa đơn GTGT` metadata, and reversal info in the bottom panel.
2. **Given** `VoucherListPage` query error, **When** `listVouchersPage` or `getVoucher` fails, **Then** an error `Alert` renders (no silent sample fallback).

## Requirements *(mandatory)*

- **FR-001**: Backend MUST expose `GET /api/v1/accounting/vouchers/{id}` returning `VoucherDetailDto` (header + `lines` + `invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code`, `correction_type`, `reversal_of_voucher_id`) scoped to `company_id`, returning `404` if not found.
- **FR-002**: `VoucherListPage.tsx` MUST preserve `onCreateNew`, `onViewDetail`, pagination (`X-Total-Count`), and add KPI Strip, date-range + search + status filters, row selection, and the 3-tab Bottom Detail Panel with precomputed `_rowKey`s.
- **FR-003**: `VoucherListPage.test.tsx` MUST verify loading, error `Alert`, populated Master Grid, and Bottom Detail Panel DOM rendering via `renderToStaticMarkup`.
