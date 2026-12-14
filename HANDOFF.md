# Money Flow — PC Handoff

**Branch:** `main` (base `e4dccb9`)

## Quick Start on New PC
```powershell
git pull origin main
cd frontend; npm install; cd ..
.\dev.ps1   # Starts backend (127.0.0.1:3000) + frontend (localhost:5173)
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
npm run check
npm test
npm run build
```

## Completed in This Session
1. **Tax Code (`MST`) as `CompanyId` PK**: `crates/domain/src/ids.rs` (`Copy` 16-byte ASCII) + `crates/store-sqlite/src/pool.rs` (`{tax_code}.db`).
2. **Day-0 Bootstrap & Setup**: `GET /api/v1/auth/bootstrap-status`, `POST /api/v1/auth/bootstrap` (`apps/server/src/auth_store.rs`), and `setup_reports_router` mounted in `apps/server/src/lib.rs`.
3. **Regime-Aware System Seeds**: `crates/domain/src/regime.rs` (`TT99` & `TT133` CoA + Tax Rates) + `crates/api/tests/cold_start_e2e.rs`.
4. **ERC Legal Fields**: `migrations/client/0014_company_erc_fields.sql` + 2-level Vietnamese address in `OnboardingWizard.svelte` + `printTemplates.ts`.
5. **Frontend UI & Views**: Tailwind CSS v4 (`@tailwindcss/vite`) with Facebook Light Mode (`#F0F2F5`, `#1877F2`), `Be Vietnam Pro` font, Luật Kế toán 88/2015/QH13 terminology, `DashboardView`, `MasterDataView`, `ReportsView`, `BankReconcileView`, `SyncDrawer`, `BootstrapView`, `OnboardingWizard`.

## Next Up
- **Demo Mode & `seed-demo` (`apps/tools`)**: 1-click Demo button on Login + `DEMO MODE` banner + Role Switcher + 4 guided review scenarios.
- **Backend Persistence**: Wire `MasterDataView`, `BankReconcileView`, and `AdminView` Audit Trail to SQLite endpoints.
- **Pilot / Parallel Run (`P9`)**: UAT on real company data.
