# Wave 2 Implementation Plan: Master Data (`ACC-MDM-*`) & Core GL (`ACC-GL-*`)

**Goal:** Implement P0 Master Data (`ACC-MDM-001..003`) and Core General Ledger & Voucher screens (`ACC-GL-001..006`) in `frontend/`, wired into `AppShell` and `WorkspacePage`.

## Tasks

1. **Navigation Update (`AppShell.tsx`, `WorkspacePage.tsx`)**
   - Add `Kế toán Tổng hợp` (`ACC-GL-001..006`) and `Danh mục` (`ACC-MDM-001..003`) menu groups in `AppShell.tsx`.

2. **Master Data (`frontend/src/pages/mdm/`)**
   - `PartnersPage.tsx` (`ACC-MDM-001`): Customers & Suppliers list with tabs (`Tất cả`, `Khách hàng`, `Nhà cung cấp`), search, and add/edit Drawer.
   - `ItemsPage.tsx` (`ACC-MDM-002`): Inventory Items & Services list with search and add/edit Drawer.
   - `WarehousesPage.tsx` (`ACC-MDM-003`): Warehouses & Units of Measure tabs.

3. **Core GL & Vouchers (`frontend/src/pages/gl/`)**
   - `VoucherListPage.tsx` (`ACC-GL-001`): Filter by date, type, status (`Nháp`/`Đã ghi sổ`/`Đã đảo`) + quick actions.
   - `VoucherFormPage.tsx` (`ACC-GL-002`): Header + dynamic `VoucherLineEditor` (`TK Nợ`, `TK Có`, `Số tiền`, `Diễn giải`) with live `Tổng Nợ == Tổng Có > 0` validation.
   - `VoucherDetailPage.tsx` (`ACC-GL-003`): Read-only posted voucher view with `Ghi đảo (Reverse)` action.
   - `GeneralLedgerPage.tsx` (`ACC-GL-004`): General Ledger & General Journal report view.
   - `TrialBalancePage.tsx` (`ACC-GL-005`): Trial Balance (`Bảng cân đối tài khoản`) with Opening, Incurred, Closing columns.
   - `PeriodClosePage.tsx` (`ACC-GL-006`): Pre-close checklist + closing transfer (`911 -> 421`) + period lock action.

4. **Verification**
   - Vitest unit test for `VoucherFormPage` double-entry balance validation (`Nợ == Có > 0`).
   - Run `npm test` and `npm run build` in `frontend/`.
   - Run `/requesting-code-review` before `git sync`.
