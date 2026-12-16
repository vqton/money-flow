# UI Review Findings — `money-flow`

**Baseline:** `docs/ui-standards/accounting-ui-standard.md`

---

## F-01: Missing Service Provider Workspace ("My Assigned Clients", Workload, Handover)
- **Affected GUI Object:** `frontend/src/App.svelte`, `frontend/src/views/PracticeView.svelte`
- **Severity:** **High**
- **Evidence:** `PracticeView.svelte:12-80` only renders a single-company `Practice Tasks & AML` list (`title`, `aml_flagged`) scoped to `companyId`.
- **Expected Behavior (§3.1, §4.1–4.3):** A dedicated Service Provider Workspace showing **My Assigned Clients** across all assigned companies, workload/deadline status, and absence/handover controls.
- **Actual Behavior:** Employees only see tasks for the currently selected `companyId`; no cross-client portfolio, deadline, or handover view exists.
- **Risk:** Service provider accountants cannot manage 10–50+ client companies or track statutory tax/closing deadlines across clients.
- **Recommended Correction:** Add a Service Provider Workspace home (`My Assigned Clients`, `Deadlines`, `Workload`) above/separate from Client Accounting Workspace.
- **Acceptance Criteria:** Employee logs in and sees all assigned client companies with regime, DB status, and upcoming deadlines before entering a specific client workspace.

---

## F-02: Mixed Platform Administration & Client Accounting Permissions
- **Affected GUI Object:** `frontend/src/lib/session.svelte.ts`, `frontend/src/App.svelte`
- **Severity:** **Critical**
- **Evidence:** `session.svelte.ts:1,25-30` defines `UserRole = 'admin' | 'controller' | 'clerk' | 'viewer'` where `admin` grants access to both `admin` (platform administration) and all accounting tabs (`gl`, `cash`, `close`, etc.), and `App.svelte:74` defaults `role` to `'admin'`.
- **Expected Behavior (§3.3, §6.1–6.2):** Separate Organization/Platform Administration from Client-Specific Accounting Roles; an employee's role must be resolved per assigned client company.
- **Actual Behavior:** Flat 4-role enum mixes platform admin with client accounting and defaults client state to `'admin'`.
- **Risk:** Privilege confusion and accidental exposure of admin/accounting actions in UI when switching clients.
- **Recommended Correction:** Separate `platformRole` from `clientRole` (per `companyId`), and default UI permissions to least-privilege until `/auth/me` or session resolves.
- **Acceptance Criteria:** Platform admin without client assignment cannot see client accounting tabs; client role updates dynamically on client switch.

---

## F-03: Hardcoded `C001` Fallback in Client Context
- **Affected GUI Object:** `frontend/src/App.svelte`
- **Severity:** **Critical**
- **Evidence:** `App.svelte:73` initializes `companies = $state<CompanyOption[]>([{ id: 'C001', name: 'C001' }]);`.
- **Expected Behavior (§9, §20):** Client context must come strictly from authenticated server-assigned companies; zero hardcoded placeholder company IDs.
- **Actual Behavior:** `C001` is hardcoded as initial state.
- **Risk:** Risk of displaying or posting against a non-existent or unintended `C001` context before auth/company list loads.
- **Recommended Correction:** Initialize `companies = []` and `companyId = ''`, requiring explicit server-resolved company selection.
- **Acceptance Criteria:** Unauthenticated or unassigned users never see `C001` in client selector.

---

## F-04: Accounting Regime Selection Lacks Business Size Gate & Recommendation/Authorization Workflow
- **Affected GUI Object:** `frontend/src/views/OnboardingWizard.svelte`, `frontend/src/views/SetupView.svelte`
- **Severity:** **High**
- **Evidence:** `OnboardingWizard.svelte:28` defaults `regime = 'TT99'` without capturing enterprise size (micro/small/medium/large) vs transaction volume; `SetupView.svelte:12,61-76` allows direct `PUT /settings` regime switching (`TT99` / `TT133`) without accountant recommendation or client authorization record.
- **Expected Behavior (§7.1–7.5):** Distinguish enterprise size, transaction volume, and statutory eligibility; require accountant assessment/recommendation and client authorization before setting or changing accounting regime.
- **Actual Behavior:** Regime is a raw dropdown/state without size criteria, warning, or authorization trail.
- **Risk:** Misclassifying SMEs/enterprises under wrong Circular (TT99 vs TT133) or silently changing regime mid-year.
- **Recommended Correction:** Add enterprise-size/eligibility fields, display accountant recommendation + client authorization confirmation, and lock regime changes when posted vouchers exist.
- **Acceptance Criteria:** Regime cannot be changed without documented client authorization and period/voucher eligibility check.

---

## F-05: Database-per-Client Status & Failure UX Missing in UI
- **Affected GUI Object:** `frontend/src/App.svelte`, `frontend/src/views/SetupView.svelte`
- **Severity:** **Medium**
- **Evidence:** `App.svelte` and `SetupView.svelte` show `companyId` only; no UI indicator for dedicated client DB status (`Active`, `Locked`, `Migrating`, `Backup`, `Error`).
- **Expected Behavior (§8.1–8.4):** Surface active client DB identity/status in workspace header and provide clear recovery/support UX on DB lock/failure.
- **Actual Behavior:** DB errors surface as generic toast/API error strings.
- **Risk:** Accountants cannot tell which client DB is active or distinguish DB-level locks/corruption from validation errors.
- **Recommended Correction:** Add client DB status badge in workspace header and structured DB error banner.
- **Acceptance Criteria:** Active client header displays company MST, regime, and DB health status.

---

## F-06: Unaccented Vietnamese & Mixed English in UI
- **Affected GUI Object:** `frontend/src/App.svelte`, `frontend/src/views/PracticeView.svelte`
- **Severity:** **Medium**
- **Evidence:** `App.svelte:95-116` (`DEMO_SCENARIOS` uses unaccented Vietnamese like `'1. Chung tu Tien mat & Ngan hang'`); `PracticeView.svelte:64-75` uses English (`Practice Tasks & AML`, `Create Task`, `Refresh Tasks`).
- **Expected Behavior (§11):** Consistent, properly accented Vietnamese statutory terminology across all production views.
- **Actual Behavior:** Unaccented Vietnamese in demo scenarios and untranslated English in `PracticeView`.
- **Risk:** Unprofessional UX for Vietnamese Chief Accountants and inconsistent statutory terminology.
- **Recommended Correction:** Normalize all UI strings to accented Vietnamese via `i18n.svelte.ts`.
- **Acceptance Criteria:** Zero unaccented Vietnamese or raw English labels in Vietnamese mode.

---

## F-07: Minimal Frontend Automated Test Coverage
- **Affected GUI Object:** `frontend/src/` (38 files total, only 3 `*.test.ts` files)
- **Severity:** **High**
- **Evidence:** Only `api/client.test.ts`, `components/DataGrid.test.ts`, and `views/MasterDataView.test.ts` exist.
- **Expected Behavior (§28–29):** Unit/component tests covering client switching, permission-denied states, voucher entry validation, and error/empty/loading states.
- **Actual Behavior:** 18 of 21 views/subviews have no automated frontend tests.
- **Risk:** Regressions in `App.svelte`, `GlView.svelte`, `SetupView.svelte`, or `AdminView.svelte` go undetected until manual runtime testing.
- **Recommended Correction:** Add Vitest component tests for `App` (client switch/RBAC), `GlView` (double-entry balance), and `SetupView` (regime/policy).
- **Acceptance Criteria:** Core accounting views have Vitest coverage for loading, empty, error, and permission-denied states.
