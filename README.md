# accounting (`money-flow`)

Audit-grade double-entry accounting engine for Vietnamese statutory accounting standards (Law 88/2015/QH13, Circular 99/2025/TT-BTC, Circular 133/2016/TT-BTC).

## Architecture
- **Pattern:** Unified Modular Monolith (`src/`)
- **Backend:** Rust 2024 + Actix Web 4 + SQLx 0.8 (PostgreSQL) + `rust_decimal::Decimal`
- **Two-Plane Database:**
  - Firm Control Plane (`migrations/control/`): provider auth (Argon2id + HTTP-only sessions), client registry, trusted DB resolver, operational audit.
  - Client Accounting Plane (`migrations/client/`): dedicated PostgreSQL database per client (`accounting_client_<mst>`).

## Implemented Phases
- **Phase 1–2:** Engineering Foundation & Firm Control Plane (`src/firm/`)
- **Phase 3:** Client Onboarding (`src/firm/onboarding.rs`)
- **Phase 4–5:** Accounting Foundation & Core Accounting (`src/accounting_core/`)
- **Phase 6:** Cash, Bank, AR & AP (`src/treasury/`)
- **Phase 7:** Trading Operations & Weighted-Average Inventory (`src/trading/`)
- **Phase 8:** Tax & Financial Statements (`src/reporting/`)
- **Phase 9:** Construction & Services (`src/industries/`)
- **Phase 10–12:** Documents, Production Hardening & Readiness (`src/ops/`)
- **Waves 10.6–10.10:** API Contract Alignment, DB Immutability & Contra-Voucher Reversal (`FULL_REVERSAL`), Tenant Isolation, Trading-to-GL/AR/AP Integration, Trading/Cash Lists, Warehouse Transfers, and Cumulative Purchase Return Guard
- **Wave 10.11:** Month-end Periodic Weighted-Average COGS Recalculation (`POST /api/v1/trading/recalculate-cost`), Company-wide Warehouse Pooling, `RETURN_OUT` `632` Variance Reconciliation, and Earlier-Period Guard
- **Wave 10.12:** Pre-Closing Health Check (`GET /api/v1/accounting/periods/{period_code}/health-check`), Atomic Period Closing with Snapshot & Audit Trail (`POST /api/v1/accounting/periods/{period_code}/close`), and Vietnamese Accountant UI (`PeriodClosePage.tsx`)
- **Wave 10.13:** Full Statutory `TT99_2025` COA Seed, Period-End P&L Closing Entries (`5xx..8xx → 911 → 4212`), and `B 01-DN` / `B 02-DN` Alignment
- **Wave 10.14:** Period-End VAT Netting (`Dr 3331 / Cr 1331`) and Controlled Period Reopening (`POST /api/v1/accounting/periods/{period_code}/reopen`) with Fiscal-Year Lock
- **Features `011`–`014` (Ledger Completeness, Regime Reports, Backup & UI Wiring):**
  - Atomic subledger void & reversal for inventory (`151`–`158`) and WIP (`154`, `621`–`623`, `627`)
  - Fixed Asset Disposal & Liquidation (`POST /api/v1/assets/{id}/dispose`, `GET /api/v1/assets/disposals`) + Assets UI
  - Multi-currency AR/AP settlement (`currency_code`, `exchange_rate`) with realized FX gain/loss (`515`/`635`) + Cash/Bank UI
  - Regime-aware `TT133_2016` (`B01a-DNN`/`B02-DNN`/`BCTC_TT133`) vs `TT99_2025` (`B 01-DN`/`B 02-DN`/`BCTC_TT99`) reports and dynamic header badge
  - Annual HTKK XML exports: CIT `03/TNDN` (`GET /api/v1/reports/htkk/cit-03tndn?year=`) and PIT `05/QTT-TNCN` (`GET /api/v1/reports/htkk/pit-05qtt?year=`)
  - Admin-only verifiable client backup/verify/restore (`/api/v1/ops/backup*`) with SHA-256 manifest & `DbHealthPage` UI
- **Frontend & Screen Design:** React 19 + TypeScript + Vite 6 + Ant Design 5 (`frontend/`, OpenAPI/TS contract `docs/api/`), complete 48-screen design & audit (`docs/design/D01`–`D14`, `docs/audit/`)

## Verification
```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

cd frontend
npm test
npm run build
```
