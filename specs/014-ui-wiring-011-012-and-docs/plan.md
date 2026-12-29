# Implementation Plan: Frontend Wiring for `011`–`012` & Documentation/CI Sync

**Branch**: `014-ui-wiring-011-012-and-docs` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

Wire all backend capabilities delivered in `011-ledger-completeness-fx` and `012-regime-reports-and-backup` into the React 19 + Ant Design 5 frontend (`frontend/src/`), synchronize `README.md`, and verify the remote CI pipeline:
1. **Fixed Asset Disposal & History** in `AssetsPrepaidPage.tsx` (`assetsApi.disposeAsset`, `assetsApi.listDisposals`).
2. **Multi-Currency AR/AP Settlement FX** in `CashBankFormPage.tsx` (`currency_code`, `exchange_rate`, currency-filtered open invoices).
3. **Regime-Aware Financial Statements (`B01a-DNN`/`B02-DNN` vs `B 01-DN`/`B 02-DN`) & Annual Tax XML (`03/TNDN`, `05/QTT-TNCN`)** in `FinancialStatementsPage.tsx` and `VatDeclarationPage.tsx`.
4. **Admin-Only Client Backup, Verify & Restore** in `DbHealthPage.tsx` (`opsApi.exportBackup`, `opsApi.verifyBackup`, `opsApi.restoreBackup`), removing the static sample table.
5. **README Sync & CI Verification** for `011`–`014`.

## Technical Context

**Language/Version**: TypeScript 5.x + React 19 (frontend), Rust 2024 edition (backend unchanged)  
**Primary Dependencies**: Ant Design 5 (`vi_VN`), TanStack Query, Vite 6, Vitest (`react-dom/server`)  
**Storage**: N/A (consumes existing PostgreSQL-backed Actix Web REST APIs)  
**Testing**: Vitest (`npm test` with `renderToStaticMarkup` DOM assertions), TypeScript + Vite (`npm run build`), `cargo test`  
**Target Platform**: Web browser (desktop/tablet `1280x800`+) + Windows/Linux server  
**Project Type**: Full-stack web application (`frontend/` + Actix Web backend)  
**Performance Goals**: Instant client-side decimal validation; `<200ms` UI state transitions  
**Constraints**: Zero-float monetary arithmetic (`BigInt` scaled decimal strings), server-derived `is_system_admin` role check, date-aware period lock checks, no silent `SAMPLE_*` fallbacks, `flexWrap: 'wrap'` toolbars + precomputed `_rowKey`  
**Scale/Scope**: 5 frontend pages/components, `frontend/src/api/client.ts`, Vitest test files, and `README.md`

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Financial Safety & Zero-Float Guarantee:** PASS — All new monetary inputs (`proceeds_amount`, `exchange_rate`, allocations) use string-backed decimal validation (`DECIMAL_RE` + `parseDecimalScaled` / `BigInt`) and never convert to JS `number`.
- **II. Two-Plane Tenant Isolation & Server-Derived Identity:** PASS — Client context uses `X-Client-Context`; backup/restore UI derives admin visibility from `me.is_system_admin` (`GET /api/v1/auth/me`).
- **III. Unified Modular Monolith & Explicit Ownership:** PASS — No backend architectural changes; frontend updates stay strictly within existing domain page modules and `frontend/src/api/client.ts`.
- **IV. Backend-First, Contract-Driven & Test-First Delivery:** PASS — Backend endpoints and `docs/api/openapi.yaml` already exist from `011`–`012`; Vitest `renderToStaticMarkup` behavioral tests will be written in TDD covering loading, success, empty, error, and permission states.
- **V. Vietnamese Statutory Fidelity & Non-Destructive Auditability:** PASS — `TT133_2016` (`B01a-DNN`/`B02-DNN`) and `TT99_2025` (`B 01-DN`/`B 02-DN`) labels match backend regime config; asset disposal and backup/restore enforce non-destructive server guards.

## Project Structure

### Documentation (this feature)

```text
specs/014-ui-wiring-011-012-and-docs/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
└── contracts/
    └── frontend-api-contracts.md
```

### Source Code (repository root)

```text
frontend/src/
├── api/
│   └── client.ts                                 # assetsApi disposal, treasuryApi FX, taxApi 03/TNDN & 05/QTT-TNCN, opsApi backup/verify/restore
├── pages/
│   ├── WorkspacePage.tsx                         # pass isSystemAdmin={me.is_system_admin} to DbHealthPage
│   ├── assets/
│   │   ├── AssetsPrepaidPage.tsx                 # asset disposal modal + disposal history table + closed-period guard
│   │   └── AssetsPrepaidPage.test.tsx            # TDD behavioral tests
│   ├── cash/
│   │   ├── CashBankFormPage.tsx                  # currency_code, exchange_rate, currency-filtered open invoices
│   │   └── CashBankFormPage.test.tsx             # TDD behavioral tests
│   ├── reporting/
│   │   ├── FinancialStatementsPage.tsx           # regime-aware form titles (B01a-DNN/B02-DNN vs B 01-DN/B 02-DN)
│   │   ├── FinancialStatementsPage.test.tsx      # TDD regime label assertions
│   │   ├── VatDeclarationPage.tsx                # 03/TNDN & 05/QTT-TNCN HTKK XML download controls
│   │   └── VatDeclarationPage.test.tsx           # TDD annual tax XML export assertions
│   └── firm/
│       ├── DbHealthPage.tsx                      # admin-only client backup export, SHA-256 verify, guarded restore
│       └── DbHealthPage.test.tsx                 # new TDD behavioral tests (admin/non-admin/verify/restore/error)
└── README.md                                     # sync documented features & commands through 014
```

**Structure Decision**: Keep all changes strictly inside existing `frontend/src/` domain pages, `frontend/src/api/client.ts`, and root `README.md`. No new backend crates or migrations required.

## Complexity Tracking

No Constitution violations.
