# Session Handoff — `money-flow`

**Date:** 2026-12-16
**Latest Pushed Commit:** `f8601d6` (`main`)
**Uncommitted Local Changes:** Admin P1 (`PATCH /api/v1/admin/users/{id}`, `DELETE /api/v1/admin/assignments`, `UserRbacAdmin.svelte`) + FAO-style category pills in `SystemMasterDataView.svelte` (all verified, ready for `git sync`).

## Completed in This Session
1. **Backend & SQL Fixes:**
   - Fixed `list_vouchers` in `apps/server/src/lib.rs` (`voucher_number`, `posting_date`, `debit`/`credit`, exact `rust_decimal::Decimal` totals, deterministic `ORDER BY`, + `http_smoke.rs` test).
   - Fixed `users.id` (`TEXT` vs `i64`) in `crates/store-sqlite/src/registry.rs` & `crates/api/src/auth.rs`; added `tracing::error!` logging in `apps/server/src/auth_store.rs`.
   - Added `POST /api/v1/admin/companies` + VietQR MST lookup (`https://api.vietqr.io/v2/business/{mst}`) in `CompanyAdmin.svelte`.
   - Added `PATCH /api/v1/admin/users/{id}` (lock/unlock/reset password) and `DELETE /api/v1/admin/assignments` + `UserRbacAdmin.svelte` wiring.
2. **Layer 1 — Built-in System Master Data:**
   - `migrations/registry/0005_system_master_data.sql` (`system_master_datasets`, `system_master_items`, immutability triggers, idempotent seeds for 7 categories).
   - Read-only `GET /api/v1/system/master-data` + `AdminView` Tab 5 (`SystemMasterDataView.svelte` with FAO-style category pills + counts).
3. **UI Standard, Audit & P0/P1 Fixes:**
   - Added `.agents/rules/accounting-ui-standard.md`, `.agents/skills/ui-review/SKILL.md`, global `C:\Users\QuangTon\.gemini\skills\svelte5\SKILL.md`, and `docs/ui-reviews/{inventory,findings,recommendations,review-report}.md`.
   - Removed `C001` fallback, derived `is_system_admin` from `/api/v1/auth/me`, fixed `SystemAdmin` login redirect to `AdminView`, added `PracticeView` multi-client switcher, `SetupView` read-only regime, and Vitest tests (`session.test.ts`, `PracticeView.test.ts`, `SetupView.test.ts`).

## Verified Gates
- **Backend:** `cargo test -p store-sqlite -p api` passed; `cargo clippy --workspace --all-targets -- -D warnings` (0 warnings). *(Note: stop running `server.exe` before `cargo run -p server` or `cargo test -p server`.)*
- **Frontend:** `cd frontend && npm test` (6 files, 12/12 tests) + `npm run check` (0 errors) + `npm run build` (exit 0, 0 warnings).

## Next Steps
1. Run `git sync` to commit and push Admin P1 + `SystemMasterDataView.svelte` + `HANDOFF.md`.
2. Restart `server.exe`: `Stop-Process -Name server -Force -ErrorAction SilentlyContinue; $env:PATH = "D:\rust\cargo\bin;$env:PATH"; cargo run -p server`.
