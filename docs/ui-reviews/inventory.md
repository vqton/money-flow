# UI Inventory — `money-flow` Frontend

**Baseline Standard:** `docs/ui-standards/accounting-ui-standard.md`  
**Inventory Scope:** All 38 files under `frontend/src/` (reconciled against `Get-ChildItem -Path frontend\src -Recurse -File`).  
**Note:** Files not read line-by-line during this pass are marked as **Uninspected (listed for coverage)** in the Test/Review column so no unverified coverage is claimed.

## 1. Shell, Entry, Styling & Context (6 files)

| File | GUI Object | Workspace | User Role | Client Context | DB Context | Accounting Regime | UI Standard Ref | Coverage / Status |
|---|---|---|---|---|---|---|---|---|
| `frontend/src/App.svelte` | App Shell, Nav, Login, Client Switcher | Mixed (Client + Admin + Practice) | `admin \| controller \| clerk \| viewer` (default `admin`) | `companyId` state + fallback `C001` | Not shown in UI | `company.regime` optional | §3, §9, §11 | Inspected (L1–120); no unit test |
| `frontend/src/lib/session.svelte.ts` | RBAC Tab Matrix & Types | Cross-workspace | `UserRole`, `NavTab`, `CompanyOption` | Single `companyId`, no per-client role map | None | `regime?: string` | §3.1–3.3, §6 | Inspected (L1–34); no unit test |
| `frontend/src/main.ts` | Vite Mount Entry | Shell | N/A | N/A | N/A | N/A | §26 | Listed |
| `frontend/src/app.css` | Tailwind v4 Global Styles | Design System | N/A | N/A | N/A | N/A | §21 | Listed |
| `frontend/src/lib/i18n.svelte.ts` | i18n Helper (`vi`/`en`) | Localization | N/A | N/A | N/A | N/A | §11 | Listed |
| `frontend/src/lib/format.ts` | Currency/Date Formatting | Formatting | N/A | N/A | N/A | N/A | §23 | Listed |

## 2. Views & Subviews (21 files)

| File | GUI Object | Workspace | User Role | Client Context | DB Context | Accounting Regime | UI Standard Ref | Coverage / Status |
|---|---|---|---|---|---|---|---|---|
| `frontend/src/views/PracticeView.svelte` | Practice Tasks & AML | Service Provider (partial) | `admin`, `controller` | Single `companyId` prop | Not shown | N/A | §3.1, §4, §18 | Inspected (L1–80); no unit test |
| `frontend/src/views/DashboardView.svelte` | Client Dashboard | Client Accounting | `admin`, `controller`, `clerk` | `companyId` | Not shown | Not shown | §3.2, §15 | Listed |
| `frontend/src/views/BootstrapView.svelte` | First-Run System Bootstrap | Platform Admin | Initial setup | None | `registry.db` | N/A | §3.3, §19 | Listed |
| `frontend/src/views/OnboardingWizard.svelte` | 3-Step Client Onboarding | Client / Admin | `admin`, `controller` | `taxCode` / `companyId` | Not shown | `TT99` default (no size/recommendation gate) | §5.2, §7.2–7.3 | Inspected (L1–80); no unit test |
| `frontend/src/views/SetupView.svelte` | Company Settings & Policy | Client Accounting | `admin`, `controller` | `companyId` | Not shown | `TT99 \| TT133` + VAT + Costing | §7.4–7.6, §10 | Inspected (L1–80); no unit test |
| `frontend/src/views/MasterDataView.svelte` | Danh mục Hub (9 items) | Client Accounting | `admin`, `controller`, `clerk` | `companyId` | Client DB | COA / Partners / Items / FX / Tax | §12 | `MasterDataView.test.ts` |
| `frontend/src/views/OpeningBalancesView.svelte` | Số dư đầu kỳ | Client Accounting | `admin`, `controller` | `companyId` | Client DB | TT99 / TT133 | §12.1, §16 | Listed |
| `frontend/src/views/GlView.svelte` | Chứng từ chung (GL) | Client Accounting | `admin`, `controller`, `clerk` | `companyId` | Client DB | Double-entry | §13 | Listed |
| `frontend/src/views/CashView.svelte` | Tiền mặt & Ngân hàng | Client Accounting | `admin`, `controller`, `clerk` | `companyId` | Client DB | Cash/Bank | §13, §17 | Listed |
| `frontend/src/views/ApArView.svelte` | Công nợ Phải thu / Phải trả | Client Accounting | `admin`, `controller`, `clerk` | `companyId` | Client DB | AR 131 / AP 331 | §13, §17 | Listed |
| `frontend/src/views/InvFaCostView.svelte` | Kho, TSCĐ & Giá thành | Client Accounting | `admin`, `controller`, `clerk` | `companyId` | Client DB | Inventory / FA / Cost | §17 | Listed |
| `frontend/src/views/BankReconcileView.svelte` | Đối chiếu Ngân hàng | Client Accounting | `admin`, `controller` | `companyId` | Client DB | Bank | §15.1 | Listed |
| `frontend/src/views/TaxPayView.svelte` | Thuế & Lương | Client Accounting | `admin`, `controller`, `clerk` | `companyId` | Client DB | VAT / PIT / Payroll | §14 | Listed |
| `frontend/src/views/CloseTaxEinvView.svelte` | Khóa kỳ & Hóa đơn ĐT | Client Accounting | `admin`, `controller` | `companyId` | Client DB | Period Close / E-Inv | §14, §16 | Listed |
| `frontend/src/views/ReportsView.svelte` | Báo cáo Tài chính | Client Accounting | All roles | `companyId` | Client DB | B01-DN / B02-DN / TB | §15 | Listed |
| `frontend/src/views/SyncDrawer.svelte` | Offline Sync Drawer | Client Accounting | Authenticated | `companyId` | IndexedDB + Outbox | N/A | §24 | Listed |
| `frontend/src/views/AdminView.svelte` | Quản trị Hệ thống | Platform / Client Admin | `admin` | Mixed | `registry.db` + Client DB | N/A | §3.3, §6, §19 | Listed |
| `frontend/src/views/admin/CompanyAdmin.svelte` | Quản lý Công ty | Platform Admin | `admin` | Multi-company | `registry.db` | N/A | §5, §8.1 | Listed |
| `frontend/src/views/admin/UserRbacAdmin.svelte` | Quản lý User & RBAC | Platform Admin | `admin` | Per-company assignment | `registry.db` | N/A | §6 | Listed |
| `frontend/src/views/admin/PeriodControl.svelte` | Khóa / Mở kỳ kế toán | Client Admin | `admin`, `controller` | `companyId` | Client DB | Period Lock | §16 | Listed |
| `frontend/src/views/admin/AuditLogView.svelte` | Nhật ký Kiểm toán | Platform / Client Admin | `admin` | `companyId` | Client DB | Audit Trail | §6.3, §19 | Listed |

## 3. Shared Components, API, Utilities & Tests (11 files)

- **Components (3):** `DataGrid.svelte` (`DataGrid.test.ts`), `EntryForm.svelte`, `QuickAddPartnerModal.svelte`
- **API & Offline (4):** `api/client.ts` (`client.test.ts`), `api/types.gen.ts`, `offline/db.ts`, `offline/crypto.ts`
- **Utilities (3):** `lib/vnWords.ts`, `lib/printTemplates.ts`, `lib/errorReporter.ts`
- **Tests (3):** `api/client.test.ts`, `components/DataGrid.test.ts`, `views/MasterDataView.test.ts`
