# Feature Specification: Partners KPI & Live AR/AP Balance Grid

**Feature Branch**: `025-partners-kpi-and-balance-ui`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: Upgrade `frontend/src/pages/mdm/PartnersPage.tsx` (`ACC-MDM-001`) to the Hybrid MISA AMIS KPI + Drawer & FAST Business Dense Grid with live `131` / `331` balances joined from `treasuryApi.arApSummary()`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Live `131` / `331` Balances & KPI Strip on `PartnersPage.tsx` (Priority: P1)

As an Accountant, I want `PartnersPage.tsx` to display a KPI summary strip (`Tổng đối tượng`, `Có MST`, `Đang có công nợ`, `Tổng dư nợ 131/331`) and a `Dư nợ hiện tại` column in both `Khách hàng (TK 131)` and `Nhà cung cấp (TK 331)` tabs, using zero-float `BigInt` (`NUMERIC(18,4)`) totals.

**Independent Test**: Render `PartnersPage` in Vitest (`renderToStaticMarkup` + mocked `useQuery`) and verify KPIs, balance column, filter pills (`Toàn bộ`, `Còn công nợ > 0`, `Chưa có MST`), and error `Alert`s.

### User Story 2 - Separate Partner Creation Drawer & Client-Switch Isolation (Priority: P1)

As an Accountant, I want the `+ Thêm khách hàng` / `+ Thêm nhà cung cấp` drawer to validate unique code and optional MST, create the partner via `mdmApi.createCustomer` / `createSupplier`, and invalidate both `['mdm', ...]` and `['treasury', 'ar-ap-summary']` queries, while `WorkspacePage.tsx` mounts `PartnersPage` with `key={activeClient?.company_id ?? 'none'}`.

### Edge Cases

- **Zero-float `BigInt`:** Sum and format `Dư nợ` strictly via `parseDecimalScaled` / `formatScaledDecimal` (`BigInt` scale 4) and `<Statistic formatter={(v) => String(v)}>`.
- **No silent sample fallback:** If `customersQuery`, `suppliersQuery`, or `arApSummaryQuery` fails, render an error `Alert`.
- **Precomputed `_rowKey`:** All `<Table>` rows use precomputed `_rowKey` strings.

## Requirements *(mandatory)*

- **FR-001**: `PartnersPage.tsx` MUST fetch `treasuryApi.arApSummary()` alongside `mdmApi.listCustomers` / `listSuppliers`, joining balances by `partner.id` (`customers` for `CUSTOMER`, `suppliers` for `SUPPLIER`).
- **FR-002**: `PartnersPage.tsx` MUST render the 4-card KPI Strip, search + filter pills (`ALL`, `WITH_BALANCE`, `NO_MST`), `Dư nợ hiện tại` column, and existing `Drawer` creation form.
- **FR-003**: `WorkspacePage.tsx` MUST key `<PartnersPage key={activeClient?.company_id ?? 'none'} />`.
- **FR-004**: `PartnersPage.test.tsx` MUST verify loading, error `Alert`, empty, and populated KPI + balance DOM states via `renderToStaticMarkup`.

## Success Criteria *(mandatory)*

- **SC-001**: `npm test` and `npm run build` in `frontend/` pass with 0 errors.
- **SC-002**: Live browser verification confirms `PartnersPage` renders KPI strip, `Dư nợ 131`/`331`, filter pills, and Drawer creation cleanly.
