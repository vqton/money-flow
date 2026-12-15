# Admin Security Gap Analysis

1. **Tenant Isolation (VERIFIED)**: Every client DB is physically isolated (`{MST}.db`), `ClientPool` validates `<= 16` ASCII alphanumeric/dash, `SystemAdmin` is blocked from tenant accounting (`403`).
2. **Gap — User Lock / Deactivation**: `users` table lacks `is_active` / `locked_at` enforcement in `RegistryAuthBackend::login`.
3. **Gap — Diagnostic `/metrics` Access**: `/metrics` is currently public on `api::router()`; should be gated or internal-only in production.
4. **Gap — High-Risk Confirmation**: Period reopen (`R4`) and DB restore (`R4`) need explicit reason + audit logging in UI.
