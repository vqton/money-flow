# Feature Specification: FAST Business Online COA & Opening Cutover UI

**Feature Branch**: `021-fast-business-coa-and-opening-ui`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: Upgrade `ChartOfAccountsPage.tsx` (FAST Business Tree-Grid + CRUD Modal) and `OpeningBalancesPage.tsx` (FAST Business 3-Tab Subledger Cutover: Non-Control GL + AR/AP `131/331` + Inventory `15x`) wired to the `019` and `020` backend APIs.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - FAST Business Tree-Grid & CRUD Modal on `ChartOfAccountsPage.tsx` (Priority: P1)

As an Accountant or Chief Accountant, I want `ChartOfAccountsPage.tsx` to display the regime-specific Chart of Accounts as an expandable parent-child tree-grid with FAST Business control flags (`is_detail`, `is_debt_account`, `is_fx_tracked`, `is_system`, `is_active`), search/filter pills, and modal CRUD (`Thêm mới`, `Thêm TK con`, `Sửa`, `Ngừng sử dụng`, `Xóa`, `Nạp DM chuẩn`).

**Why this priority**: Backend `020` now provides the full `TT99_2025` / `TT133_2016` COA hierarchy and leaf-posting guards; the UI must expose them cleanly so accountants can manage sub-accounts without hitting hidden `422` errors.

**Independent Test**: Render `ChartOfAccountsPage` in Vitest (loading, populated tree, empty, error) and verify live in browser: search/filter, seed button, add child `11211` under `1121`, deactivate/reactivate via `PATCH`, and blocked delete alert on system account.

**Acceptance Scenarios**:

1. **Given** an active client, **When** `ChartOfAccountsPage` loads, **Then** it fetches `GET /api/v1/accounting/accounts` and renders a hierarchical expandable tree (`parent_code` -> children) with regime badge (`TT99/2025` or `TT133/2016`), `Bậc`, `Tính chất` (`Dư Nợ` / `Dư Có` / `Lưỡng tính`), `TK chi tiết`, `Công nợ`, `Ngoại tệ`, and `Trạng thái` tags.
2. **Given** a `CHIEF_ACCOUNTANT` or `ADMIN` user clicking `Thêm TK con` on `1121`, **When** submitting the modal, **Then** `POST /api/v1/accounting/accounts` creates the child account with `parent_code: "1121"` and refreshes the tree.
3. **Given** a non-chief/admin user (`ACCOUNTANT`), **When** viewing `ChartOfAccountsPage`, **Then** `Nạp DM chuẩn`, `Thêm mới`, `Sửa`, and `Xóa` actions are hidden/disabled according to server-derived `GET /api/v1/auth/me` role.

---

### User Story 2 - FAST Business 3-Tab Subledger Opening Cutover on `OpeningBalancesPage.tsx` (Priority: P1)

As a Chief Accountant onboarding opening balances, I want `OpeningBalancesPage.tsx` to provide a 3-tab FAST Business cutover workspace (**1. TK Tổng hợp**, **2. Công nợ đầu kỳ (131/331)**, **3. Tồn kho đầu kỳ (15x)**) with live zero-float `BigInt` debit/credit equilibrium totals, FX-to-VND calculation, date-aware period lock check, and atomic `POST /api/v1/accounting/opening-balances`.

**Why this priority**: Backend `019` rejects naked `131`/`331`/`15x` rows on `POST /api/v1/accounting/opening-balances` (`422 CONTROL_ACCOUNT_REQUIRES_SUBLEDGER`), so the UI must separate GL rows from AR/AP and Inventory subledger grids.

**Independent Test**: Render `OpeningBalancesPage` in Vitest (loading, loaded snapshot, error) and verify live in browser: enter GL + AR/AP (including USD FX) + Inventory rows, verify live `Tổng Nợ == Tổng Có` KPI bar, post `201 Created`, reload `GET /api/v1/accounting/opening-balances`, and verify idempotency/conflict alerts.

**Acceptance Scenarios**:

1. **Given** an existing opening cutover snapshot, **When** `OpeningBalancesPage` mounts, **Then** `GET /api/v1/accounting/opening-balances` populates `posting_date`, non-control GL `rows`, `ar_ap_items`, and `inventory_items` across the 3 tabs.
2. **Given** Tab 2 (`Công nợ đầu kỳ`) with `currency_code = "USD"`, `foreign_amount = "100"`, `exchange_rate = "25000"`, **When** computing the VND equivalent, **Then** scaled `BigInt` / decimal math displays `2,500,000` VND and rolls it into `Tổng Nợ` / `Tổng Có` without JS `number` floats.
3. **Given** a `posting_date` in a closed period, **When** viewing `OpeningBalancesPage`, **Then** a date-aware period-lock banner warns the user and disables submission (matching `start_date <= postingDate <= end_date`).

---

### User Story 3 - Behavioral DOM Tests & Client-Switch Isolation (Priority: P2)

As an engineering team, we want Vitest DOM tests (`renderToStaticMarkup` + `vi.mock('@tanstack/react-query')`) for both pages and full `npm test && npm run build` + live browser verification.

**Acceptance Scenarios**:

1. **Given** `ChartOfAccountsPage.test.tsx` and `OpeningBalancesPage.test.tsx`, **When** running `npm test`, **Then** loading, success, empty, and error states are asserted via DOM markup (never `typeof Component === 'function'`).
2. **Given** a user switching clients in the header, **When** React Query clears and refetches, **Then** both COA tree and Opening Balances snapshot reset cleanly to the newly selected client's data.

---

### Edge Cases

- **Zero-float monetary inputs:** All monetary, quantity, and exchange-rate fields on `OpeningBalancesPage.tsx` MUST use decimal strings + scaled `BigInt` (`NUMERIC(18,4)`) helpers—never `Number()`, `parseFloat()`, or `InputNumber` without `stringMode`.
- **No silent sample fallback:** If `listAccounts`, `getOpeningBalances`, `listCustomers`, `listSuppliers`, `listWarehouses`, or `listItems` fails, render an AntD `Alert` with the error message and default to `[]` (never hardcoded sample arrays).
- **Precomputed `_rowKey`:** All AntD `<Table>` components must pass precomputed `_rowKey` strings (never deprecated `(record, idx) => ...` signatures).

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `frontend/src/api/client.ts` MUST expose typed DTOs & methods for `AccountDto` (hierarchy & control flags), `upsertAccount`, `patchAccount`, `deleteAccount`, `seedAccounts`, `getOpeningBalances`, and `postOpeningBalances` (`OpeningBalancesRequest` with `rows`, `ar_ap_items`, `inventory_items`).
- **FR-002**: `ChartOfAccountsPage.tsx` MUST render an expandable tree-table built from `parent_code` relationships, search input, filter pills (`Tất cả`, `TK chi tiết`, `Công nợ`, `Ngoại tệ`, `Ngừng sử dụng`), `Nạp DM chuẩn` button, and a Create/Edit modal with `parent_code` selector and control checkboxes.
- **FR-003**: `ChartOfAccountsPage.tsx` MUST enforce server-derived `CHIEF_ACCOUNTANT` / `ADMIN` role checks from `GET /api/v1/auth/me` before showing mutation controls.
- **FR-004**: `OpeningBalancesPage.tsx` MUST render the 3-tab cutover layout (`TK Tổng hợp`, `Công nợ đầu kỳ`, `Tồn kho đầu kỳ`) with a zero-float `BigInt` summary bar (`Tổng Nợ`, `Tổng Có`, `Chênh lệch`) and date-aware period-lock indicator.
- **FR-005**: `OpeningBalancesPage.tsx` MUST filter control accounts (`131*`, `331*`, `151–153`, `155–158`) out of Tab 1 GL input (or block with inline guidance to use Tab 2/3) and rotate `idempotency_key` only in `onSuccess` (or explicit reset).
- **FR-006**: Both pages MUST surface `useQuery` error `Alert`s on API failure and use precomputed `_rowKey` on all `<Table>` components.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `npm test` (including `ChartOfAccountsPage.test.tsx` and `OpeningBalancesPage.test.tsx`) and `npm run build` (`tsc -b && vite build`) pass with 0 errors.
- **SC-002**: Live browser verification confirms COA tree expansion, custom child creation (`11211`), 3-tab opening cutover submission (`201 Created`), and snapshot reload (`GET`).
