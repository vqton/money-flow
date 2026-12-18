# Wave 6 Plan: Frontend Completion Audit (Read-Only)

**Goal:** Perform a read-only audit of `frontend/src/` against `docs/design/D04-complete-screen-inventory.md` and `docs/design/D08-screen-specification.md`.

## Tasks

1. **Screen & Route Mapping**
   - Map every `RouteKey` and page in `frontend/src/` against the 47 screens in `D04-complete-screen-inventory.md` (implemented vs. deferred).
2. **Stub, Mock & Hardcoded Audit**
   - Inventory all `useState` stubs, hardcoded sample arrays, and toast-only handlers across `firm/`, `setup/`, `mdm/`, `gl/`, `cash/`, `trading/`, `inventory/`, `reporting/`, `ops/`, `industries/`.
3. **State, Permission & Flag Audit**
   - Verify loading/empty/error/validation states, `queryClient.clear()` on client switch & logout, `me.is_system_admin`, `enableConstruction`, `enableServices`.
4. **Test Coverage Audit**
   - Identify missing Vitest & Playwright/browser E2E tests.
5. **Deliverables**
   - `docs/design/D14-frontend-completion-report.md` (Frontend Completion Report + Backend Integration Gap List).
