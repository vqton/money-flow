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
- **ERP Shell & Features `015`–`017` (MISA AMIS-Grade Reporting & Navigation):**
  - Two-plane ERP shell (`AppShell.tsx`): Top Bar Workspace Switcher (`Văn phòng` / `Khách hàng`), User Avatar menu, `+ Lập nhanh` CTA, `Ctrl+K` Command Palette, 5-pillar Client Menu, `is_system_admin`-gated `Quản trị Hệ thống`, and mobile `Drawer`
  - **015 (`B 01-DN` / `B01a-DNN`):** 5-column Statement of Financial Position (`Chỉ tiêu`, `Mã số`, `Thuyết minh`, `Số cuối năm`, `Số đầu năm`), `Tham số` modal, zero-row filter, `Nạp lại`, Print & Export dropdown, `Thuyết minh` jump, and Drill-Down Drawer
  - **016 (`B 02-DN` / `B02-DNN`):** 16-line comparative Income Statement (`01`–`60`, `Kỳ này` vs `Kỳ trước`) with `BigInt` exact decimal arithmetic
  - **017 (`B 03-DN` / `B03-DNN` & `B 09-DN` / `B09-DNN`):** Structured Cash Flow (`I. HĐKD`, `II. HĐĐT`, `III. HĐTC`, reconciliation banner) and collapsible multi-section Financial Notes (`I & II`, `V.01`, `V.04` Inventory, `V.08`, `V.17`, `V.25`, `VI` P&L)
- **Features `035`–`038` (FA Hub, Dev Boot, VCB FX Sync & Cash/Bank Hub):**
  - **035 (`FA Hub`):** Append-only `asset_depreciation_lines` (`0027`), opening accumulated depreciation, `GET/PATCH /api/v1/assets/fixed-assets/{id}` (`Thẻ TSCĐ` Drawer), `GET /api/v1/assets/depreciation-schedule`, 4 KPI cards, and `Mẫu S21-DN` Register
  - **036 (`Dev Boot & Stability`):** Root `<ErrorBoundary>`, `GET /` landing page on `:8080`, `start.ps1` dual `:8080/health` + `:5173/src/main.tsx` readiness gate, and Vite `Cache-Control: no-store` + `optimizeDeps.include`
  - **037 (`VCB Exchange Rate Sync`):** `GET /api/v1/accounting/exchange-rates/vcb` (`reqwest` + exact `Decimal`, holiday `Data: null` guard) + `VcbSyncContent` modal in `CurrenciesTab` (`Mua CK` / `Bán ra` / `Bình quân CK/Bán`)
  - **038 (`Cash & Bank Hub`):** `POST /api/v1/treasury/cash/transfers`, `GET /api/v1/treasury/cash/overview`, `GET /api/v1/treasury/cash/book` (`S07-DN` / `S08-DN`), 4 KPI cards, `CashDirectModal`, `CashTransferModal`, and `CashBookTab`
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
