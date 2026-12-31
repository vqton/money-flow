# Session Handoff — `money-flow`

**Date:** 2026-12-31  
**Branch:** `main` (`035`–`037` committed; `038` + `GEMINI.md` + `README.md` ready to commit & push)

## Completed in This Session
1. **`035-fa-hub-upgrade` (Fixed Assets Hub):**
   - `migrations/client/0027_asset_depreciation_lines.sql` (append-only trigger + `src/ops/backup.rs` topological table entry).
   - Split `src/assets/` (`mod.rs`, `fixed_assets.rs`, `depreciation.rs`, `disposal.rs`); added `opening_accumulated_depreciation`, `GET/PATCH /api/v1/assets/fixed-assets/{id}` (`audit_logs` `UPDATE_FIXED_ASSET`), `GET /api/v1/assets/depreciation-schedule`, and `tests/assets_hub_integration.rs`.
   - Frontend: 4 KPI cards, `AssetCardDrawer` (`AssetCardContent`), `DepreciationScheduleTab`, `AssetRegisterS21Tab` (`S21-DN`).
2. **`036-dev-boot-and-error-boundary` + Vite Dev Stability:**
   - `ErrorBoundary` (`frontend/src/components/ErrorBoundary.tsx`), `GET /` landing (`src/lib.rs`), `start.ps1` dual readiness + `finally` cleanup, Vite `host: '127.0.0.1'` + `Cache-Control: no-store` + `optimizeDeps.include` (`src/viteConfig.test.ts`).
3. **`037-vcb-exchange-rate-sync` (Vietcombank FX Sync):**
   - `GET /api/v1/accounting/exchange-rates/vcb` (`src/accounting_core/vcb_fx.rs`, `LazyLock<reqwest::Client>`, `Option<Vec<...>>` holiday `Data: null` guard, exact `Decimal`, `401` test).
   - `VcbSyncContent` modal in `CurrenciesTab.tsx` (`TRANSFER` / `SELL` / `AVERAGE`, offline warning `Alert`).
4. **`038-cash-bank-hub-upgrade` (Cash & Bank Hub):**
   - `src/treasury/cash_hub.rs` (`POST /api/v1/treasury/cash/transfers`, `GET /api/v1/treasury/cash/overview` un-limited SQL KPIs, `GET /api/v1/treasury/cash/book` `S07-DN`/`S08-DN`) + `tests/cash_hub_integration.rs`.
   - Frontend: `CashBankListPage.tsx` (4 KPIs + date/account filters), `CashDirectModal.tsx`, `CashTransferModal.tsx`, `CashBookTab.tsx` (dynamic leaf `111*`/`112*`/counterpart accounts, 3-row `Input.TextArea` descriptions, `key={activeClient?.company_id ?? 'none'}` in `WorkspacePage.tsx`).
5. **`/learn` Rules:** Updated `GEMINI.md` with `/requesting-code-review` Done Gate, AntD `*Content` SSR Drawer testing, `connect_lazy` `401` tests, external HTTP proxy guards, Vite `no-store` + `optimizeDeps`, PowerShell `finally` cleanup, and manual `git sync` cmdlet output.

## Verified Gates
- **Rust:** `cargo fmt --all --check` (pass), `cargo clippy --all-targets -- -D warnings` (0 warnings), `cargo test` (`112/112` unit tests pass), `cargo test --test cash_hub_integration -- --ignored --nocapture` (`1/1` pass).
- **Frontend:** `npm test` (`45/45` files, `160/160` tests pass), `npm run build` (`tsc -b && vite build` pass); targeted cash Vitest (`2/2` files, `10/10` tests pass) + `vite build` re-verified after `Input.TextArea` edit.
- **Browser E2E:** Verified `/assets` (`84c41e0c`) and `/cash-bank` (`113acefe`) with zero console/API errors.
- **Review & Index:** `/requesting-code-review` passed for `035`, `036`, `037`, Vite TDD, and `038`; `codegraph sync` up to date; zero orphan processes.

## Next Steps
1. Run `git add -A; git commit ...; git pull --rebase; git push` in terminal to sync `038` + `README.md` + `HANDOFF.md`.
2. Start app anytime via `.\start.ps1 -Open` (opens `http://127.0.0.1:5173/`).
