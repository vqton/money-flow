# Wave 5 Implementation Plan: P2 Extensions (Final Wave)

**Goal:** Implement the final wave of P2 screens (`FIRM-SET-001`, `ACC-CON-001`, `ACC-SVC-001`) in `frontend/`, keeping Construction and Services hidden unless enabled in `CompanySetupPage` (`ACC-SET-001`).

## Tasks

1. **Firm Settings (`FIRM-SET-001`)**
   - `FirmSettingsPage.tsx`: Provider name, backup directory, and default regime settings.

2. **Industry Extensions (`frontend/src/pages/industries/`)**
   - `ConstructionProjectsPage.tsx` (`ACC-CON-001`): Projects & Contracts list, WIP (`154`), and revenue tracking.
   - `ServiceContractsPage.tsx` (`ACC-SVC-001`): Service contracts, milestones, and revenue recognition.

3. **Capability-Driven Navigation (`AppShell.tsx`, `WorkspacePage.tsx`)**
   - Add `FIRM-SET-001` to Firm menu; conditionally show `ACC-CON-001` and `ACC-SVC-001` in Client menu when enabled.

4. **Verification**
   - Run `npm test` and `npm run build` in `frontend/`.
   - Run `/requesting-code-review` before `git sync`.
