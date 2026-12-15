# Admin & Operations Implementation Plan (Incremental Slices)

## Recommended Minimal Architecture
- Reuse `RegistryStore` (`registry.db`), `RequireSystemAdmin`, `audit_logs`, `DataGrid`, `EntryForm`, and `accounting` CLI.
- **Slice 1 (Foundation)**: User activation/lock (`is_active` in `users`) + Session revocation UI.
- **Slice 2 (Client Lifecycle)**: Client status (`ONBOARDING` -> `ACTIVE` -> `SUSPENDED` -> `TERMINATED`) in `AdminView` / `PracticeView`.
- **Slice 3 (Security & Ops)**: Gate `/metrics` behind `RequireSystemAdmin` or internal network + add `R4` confirmation/reason dialog for Period Reopen.
- **Slice 4 (Optional)**: Organization/Employee directory & Service SLA if needed for firm management.
