# Money Flow — PC Handoff

**Branch:** `main` (base `ea0de38`)

## Quick Start on New PC
```powershell
git pull origin main
cd frontend; npm.cmd install; cd ..
powershell -ExecutionPolicy Bypass -File .\dev.ps1   # Seeds demo + starts backend (127.0.0.1:3000) + frontend (localhost:5173)
```
*(If `cargo` is not on `PATH`, `dev.ps1` prepends `D:\rust\cargo\bin` automatically.)*

## Verify Backend & Frontend
```powershell
# Backend
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Frontend
cd frontend
npm.cmd run check
npm.cmd test
npm.cmd run build
```

## Completed in This Session
1. **Tax Code (`MST`) as `CompanyId` PK**: `crates/domain/src/ids.rs` (`Copy` 16-byte ASCII) + `crates/store-sqlite/src/pool.rs` (`{tax_code}.db`).
2. **Day-0 Bootstrap & Setup**: `GET /api/v1/auth/bootstrap-status`, `POST /api/v1/auth/bootstrap` (`apps/server/src/auth_store.rs`), and `setup_reports_router` mounted in `apps/server/src/lib.rs`.
3. **Regime-Aware System Seeds**: `crates/domain/src/regime.rs` (`TT99` & `TT133` CoA + Tax Rates) + `crates/api/tests/cold_start_e2e.rs`.
4. **ERC Legal Fields**: `migrations/client/0014_company_erc_fields.sql` + 2-level Vietnamese address in `OnboardingWizard.svelte` + `printTemplates.ts`.
5. **Demo Mode & `seed-demo` (`apps/tools`)**: Idempotent `seed-demo` CLI (`0312345678`, TT99, 3 role-scoped demo users, 4 vouchers), `POST /api/v1/auth/demo-login` & `demo-switch-role` (gated by `DEMO_MODE=true`), 1-click Demo button, `DEMO MODE` banner, Role Switcher, and 4 guided review scenarios in `App.svelte` + `dev.ps1`.
6. **Backend Persistence for MasterData, BankReconcile, Audit Trail**:
   - `migrations/client/0015_partners.sql` + `crates/store-sqlite/src/{master_data_repo,bank_reconcile_repo,audit_repo}.rs`
   - `crates/api/src/{master_data,bank_reconcile,audit_logs}.rs` + `apps/server/src/ops_backends.rs`
   - Wired `MasterDataView.svelte`, `BankReconcileView.svelte`, and `AdminView.svelte` Audit Trail to SQLite endpoints.

## Next Up
- **Document-to-GL UX**: Make Cash/AP/AR forms primary entry points; keep raw GL Grid for adjustments/closing.
- **E-Invoice & Bank Statement Import**: Excel/XML import for VN SME accountants.
- **Pilot / Parallel Run (`P9`)**: UAT on real company data.
