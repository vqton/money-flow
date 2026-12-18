# Wave 10.1 — Post-Integration Gap Audit & Accounting Module Readiness (`D01`–`D12`)

**Date:** 2026-12-18  
**Branch / Commit:** `main` @ `93dc15d`  
**Mode:** Read-Only Audit (no source code, schema, dependency, or Git history modified).

---

## D01 — Verified Project Status Report

| Check | Command | Observed Result |
|---|---|---|
| Git status | `git status -s` | `M .gitignore`, `D dev.ps1`, `?? frontend/tsconfig.tsbuildinfo` |
| Rust format | `cargo fmt --all --check` | Passed (0 diffs) |
| Rust lint | `cargo clippy --all-targets -- -D warnings` | Passed (0 warnings) |
| Rust unit tests | `cargo test` | 23 passed, 0 failed |
| Live PostgreSQL smoke | `cargo test --test postgres_smoke -- --ignored` | 1 passed, 0 failed (1.75s) |
| Frontend tests | `cd frontend; npm test` | 4 files, 7 tests passed |
| Frontend build | `cd frontend; npm run build` | 0 errors |
| Browser E2E | `http://localhost:5173/` | Login → Firm Dashboard → Client List → Onboarding → Logout passed |

---

## D02 — Complete 48-Screen Reconciliation Matrix

- **A. Fully Integrated (6):** `AUTH-001` (`LoginPage`), `FIRM-DASH-001` (`FirmDashboardPage`), `FIRM-CLI-001` (`ClientListPage`), `FIRM-CLI-002` (`ClientDetailPage`), `FIRM-ONB-001` (`ClientOnboardingPage`), `ACC-SET-001` (`CompanySetupPage`).
- **B. Partially Integrated (5):** `ACC-SET-002` (`AccountingPeriodsPage`), `ACC-SET-004` (`OpeningBalancesPage`), `ACC-MDM-001` (`PartnersPage`), `ACC-GL-002` (`VoucherFormPage`), `ACC-GL-003` (`VoucherDetailPage`).
- **C. UI-Only / Local State (28):** `AUTH-002`, `FIRM-OPS-001`, `FIRM-AUD-001`, `FIRM-SET-001`, `ACC-DASH-001`, `ACC-SET-003`, `ACC-MDM-002..003`, `ACC-GL-001`, `ACC-GL-004..006`, `ACC-CASH-001..002`, `ACC-PUR-001..002`, `ACC-SAL-001..002`, `ACC-INV-001..002`, `ACC-INV-004`, `ACC-ARAP-001`, `ACC-TAX-001`, `ACC-REP-001`, `ACC-DOC-001`, `ACC-AUD-001`, `ACC-CON-001`, `ACC-SVC-001`.
- **E. Not Implemented (9):** `ACC-SET-005`, `ACC-MDM-004`, `ACC-CASH-003..004`, `ACC-PUR-003`, `ACC-SAL-003`, `ACC-ARAP-002`, `ACC-INV-003`, `ACC-INV-005`.

---

## D03 — Remaining `useState` & Mock Data Inventory

- **Presentation-only `useState` (Keep):** `search`, `tab`, `drawerOpen`, `collapsed`, `step`, `confirmDbName`.
- **Persistent business data `useState` / hardcoded arrays (Replace with API):**
  - **Trading (`Purchase*`, `Sales*`):** Hardcoded invoice arrays; `onFinish` toast-only.
  - **Inventory (`Inventory*`):** Hardcoded movement arrays, `availableStock = 50` constant, illustrative `100/100` weighted-avg.
  - **Cash (`CashBank*`):** Hardcoded `SAMPLE_CASH`; `onFinish` toast-only.
  - **Reporting (`ArApSummary`, `VatDeclaration`, `FinancialStatements`):** Hardcoded sample tables & toast-only export buttons.

---

## D04 — Frontend-to-Backend Integration Gap Report

- **Critical:** `frontend/src/api/client.ts` defines `cashApi`, `tradingApi`, `inventoryApi`, `reportingApi`, `glApi.listVouchers`, `glApi.trialBalance`, but the corresponding UI pages are not yet wired to them, and `docs/api/openapi.yaml` only covers 9 paths.

---

## D05 — Accounting Module Readiness Matrix

| Module | Frontend | Backend | Gaps |
|---|---|---|---|
| 1–4. Setup, Config, MDM, Opening | A/B | Implemented | Wire `ChartOfAccountsPage` & `WarehousesPage` to `GET` endpoints |
| 5–6. Purchasing & Sales | C | Implemented (`src/trading/`) | Wire `tradingApi` + line-item grids |
| 7. Inventory & Weighted-Avg | C | Implemented (`src/trading/`) | Wire `inventoryApi` + real stock check |
| 8–9. Cash, Bank, AR & AP | C | Implemented (`src/treasury/`) | Wire `cashApi` & `reportingApi.arApSummary` |
| 10. General Ledger | B/C | Implemented (`src/accounting_core/`) | Wire `VoucherList`, `GeneralLedger`, `TrialBalance` |
| 11–13. Tax, BCTC, Period Close | C | Implemented (`src/reporting/`) | Wire `VatDeclaration`, `FinancialStatements`, `PeriodClose` |

---

## D06 — Database Architecture Decision Record (ADR)

- **Decision:** **PostgreSQL 16+ as Official Target** (Reject MariaDB & Dual-DB).
- **Evidence:** `Cargo.toml` / `sqlx` 0.8, `migrations/{control,client}/*.sql`, `tests/postgres_smoke.rs`, and local PostgreSQL 16.14 are all verified and passing. Dual-DB doubles migration/SQL dialect maintenance with zero business value for on-prem single-provider deployment.

---

## D07 — Accounting Integrity Gap Report

- **Implemented (Backend Unit-Tested):** `rust_decimal::Decimal` zero-float, `Nợ == Có > 0` voucher validation, gapless voucher numbering, negative stock block, weighted-average calculation, period date validation.
- **Planned / Missing E2E:** Live DB transaction rollback tests, idempotency key enforcement on HTTP POST, and automated Inventory-to-GL (`156`) / AR (`131`) / AP (`331`) reconciliation integration tests.

---

## D08 — Security & Tenant Isolation Gap Report

- **Implemented:** Argon2id + HTTP-only session cookie, `ActiveClient::resolve` (`status == "ACTIVE"`), `queryClient.clear()` on switch/logout, `me.is_system_admin === true` UI gate.
- **Gap:** No automated HTTP integration test proving Client A cannot read/write Client B's database under concurrent requests.

---

## D09 — Test Coverage Gap Report

- **Missing:** Cross-client isolation integration test (Client A vs Client B), Voucher Post → Reverse → Closed Period (`422`) E2E test, and Purchase → Inventory → Trial Balance E2E test.

---

## D10 — Prioritized Wave 10 Implementation Roadmap

1. **Slice 1:** `VoucherListPage` + `GeneralLedgerPage` + `TrialBalancePage` (`glApi`).
2. **Slice 2:** `Purchase*` + `Sales*` + `Inventory*` (`tradingApi` + `inventoryApi`).
3. **Slice 3:** `CashBank*` + `ArApSummaryPage` (`cashApi` + `reportingApi`).
4. **Slice 4:** `VatDeclarationPage` + `FinancialStatementsPage` + `PeriodClosePage`.

---

## D11 — Definition of Done (Per Module)

Backend unit/integration tests pass + `openapi.yaml` updated + frontend wired via `useQuery`/`useMutation` (no `useState` business stubs) + `npm test` & `npm run build` pass + `/requesting-code-review` 0 Critical/High findings.

---

## D12 — Final Independent Review & Completion Gate

- **Gate Status:** **READY WITH CONDITIONS**
- **First Module to Implement:** **General Ledger (`VoucherListPage`, `GeneralLedgerPage`, `TrialBalancePage`)** — every downstream module (Purchasing, Sales, Inventory, Cash) posts into GL and reconciles against Trial Balance.
