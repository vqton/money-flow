# Wave 1 Implementation Plan: Firm Control (`FIRM-*`) & Client Setup (`ACC-SET-*`)

**Goal:** Implement the shared `AppShell` and Wave 1 P0 screens (`FIRM-DASH-001`, `FIRM-CLI-001..002`, `FIRM-ONB-001`, `ACC-DASH-001`, `ACC-SET-001..004`) in `frontend/`, wired to the existing Actix Web + PostgreSQL backend.

## Tasks

1. **Shared Shell & Context (`frontend/src/components/`)**
   - `AppShell.tsx`: 240px collapsible sidebar (Firm vs Client menu), 56px topbar with `ClientSelector` (`queryClient.clear()` on switch) and `PeriodSelector` (`Đang mở` / `Đã khóa` badge).
   - `StatusBadge.tsx`: Semantic status badges (`ACTIVE`, `INACTIVE`, `Đang mở`, `Đã khóa`, `Nháp`, `Đã ghi sổ`).

2. **Firm Control Plane (`frontend/src/pages/firm/`)**
   - `FirmDashboardPage.tsx` (`FIRM-DASH-001`): KPI cards + client readiness table.
   - `ClientListPage.tsx` (`FIRM-CLI-001`): Search/filter by MST, name, status, regime + link to onboarding.
   - `ClientDetailPage.tsx` (`FIRM-CLI-002`): Tabs for Legal Info, Regime/Config, DB Health, and Activate/Suspend actions.
   - `ClientOnboardingPage.tsx` (`FIRM-ONB-001`): 5-step AntD `Steps` wizard (MST/Legal → Regime → Provision DB → Master/Opening → Activate).

3. **Client Workspace & Setup (`frontend/src/pages/setup/`)**
   - `WorkspacePage.tsx` (`ACC-DASH-001`): Upgrade shell to Cash/AR/AP/Inventory KPIs + pending work alerts + quick actions.
   - `CompanySetupPage.tsx` (`ACC-SET-001`): Company info, regime (`TT99`/`TT133`), weighted-average policy, negative-stock toggle, capability toggles.
   - `AccountingPeriodsPage.tsx` (`ACC-SET-002`): Period list with `Khóa sổ` / `Mở khóa` actions.
   - `ChartOfAccountsPage.tsx` (`ACC-SET-003`): Searchable CoA table + add sub-account drawer.
   - `OpeningBalancesPage.tsx` (`ACC-SET-004`): Editable opening balance grid with live `Tổng Nợ == Tổng Có` check.

4. **Verification**
   - Vitest tests for `ClientSelector` (`queryClient.clear()`), `OpeningBalancesPage` (`Nợ == Có` validation), and `ClientOnboardingPage` stepper.
   - Run `npm test` and `npm run build` in `frontend/`.
   - Run `/requesting-code-review` before `git sync`.
