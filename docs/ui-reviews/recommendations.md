# Prioritized UI Recommendations — `money-flow`

## P0 — Security, Isolation & Role Separation (Immediate)
1. **Remove `C001` fallback & default `'admin'` role (`F-02`, `F-03`):**
   - Initialize `companies = []`, `companyId = ''`, and least-privilege role until server session resolves.
   - Separate `platformRole` (Platform Admin) from `clientRole` (per-company accounting role) in `session.svelte.ts`.

## P1 — Service Provider Workspace & Regime Governance (Next)
2. **Build Service Provider Home (`F-01`):**
   - Upgrade `PracticeView.svelte` / add portfolio view: **My Assigned Clients** (MST, regime, DB status, pending deadlines, handover).
3. **Add Regime Eligibility & Authorization Gate (`F-04`):**
   - Capture enterprise size (micro/small/medium/large) separately from transaction volume in `OnboardingWizard.svelte` and `SetupView.svelte`.
   - Record accountant recommendation + client authorization before regime selection/change.
4. **Expand Vitest Coverage (`F-07`):**
   - Add tests for client switching, permission-denied, `GlView` double-entry equilibrium, and `SetupView`.

## P2 — DB-per-Client UX & Localization (Hardening)
5. **Surface Client DB Status (`F-05`):**
   - Show active client MST, regime badge, and DB health/lock status in workspace header.
6. **Complete Vietnamese Localization (`F-06`):**
   - Replace unaccented Vietnamese (`DEMO_SCENARIOS`) and English labels (`PracticeView.svelte`) with standard accented Vietnamese.
