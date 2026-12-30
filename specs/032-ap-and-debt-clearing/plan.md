# Implementation Plan: AP Hub (331), Supplier Drawer, Payment Pre-Fill & Standalone Debt Clearing (`Cấn trừ công nợ`)

**Branch**: `032-ap-and-debt-clearing` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/032-ap-and-debt-clearing/spec.md)
**Input**: Feature specification from `specs/032-ap-and-debt-clearing/spec.md`

## Summary

Deliver full Accounts Payable (`331`) symmetry with AR (`131`) plus standalone post-hoc `Cấn trừ công nợ` for both `CUSTOMER` (`131`) and `SUPPLIER` (`331`):
- **Backend (`src/treasury/clearing.rs` + `migrations/client/0025_ar_ap_clearing_runs.sql`)**:
  - `GET /api/v1/treasury/ar-ap/unapplied-credits` — lists posted `DECREASE` subledger documents (`131`/`331` advances, unapplied receipts/payments, returns) with remaining unapplied amount `> 0`.
  - `POST /api/v1/treasury/ar-ap/clear` — atomically pairs one or more unapplied `DECREASE` documents with open `INCREASE` invoices for the same `(company_id, partner_type, partner_id, currency_code)` in `ar_ap_allocations`, enforces `idempotency_key` (`201 -> 200` replay, `409` on mismatch), posts realized FX `515`/`635` if rates differ (with `ensure_open_period`), and writes `audit_logs` (`CLEAR_AR_AP`).
- **Frontend (`frontend/src/`)**:
  - **AP Hub (`ArApSummaryPage.tsx`)**: 4 AP KPI cards (`Tổng phải trả 331`, `Trong hạn 0–30 ngày`, `Quá hạn > 30 ngày`, `Trả trước NCC chưa cấn trừ`), searchable `Phải trả người bán (331)` table with `[Chi tiết]` + `[Trả tiền]`, `Hóa đơn mua chưa trả` tab, and **`Cấn trừ công nợ`** tab (`131` & `331` dual-panel matching).
  - **Partner Drawer (`PartnerArApDrawer.tsx`)**: Generalized from `CustomerArDrawer.tsx` to support both `CUSTOMER` (`131`) and `SUPPLIER` (`331`).
  - **Payment Pre-fill (`CashBankFormPage.tsx` + `WorkspacePage.tsx`)**: Generalize `ArReceiptDraft` → `SettlementDraft` (`'AR_RECEIPT' | 'AP_PAYMENT'`).

## Technical Context

**Language/Version**: Rust (2024 edition) + TypeScript 5.x / React 19  
**Primary Dependencies**: Actix Web 4, SQLx 0.8, `rust_decimal::Decimal`, Ant Design 5 (`vi_VN`), TanStack Query, Vitest  
**Storage**: PostgreSQL 16+ (per-client DB, `migrations/client/0025_ar_ap_clearing_runs.sql`, existing `ar_ap_ledger` + append-only `ar_ap_allocations`)  
**Testing**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all --check`, live PG integration test (`-- --ignored`), `cd frontend && npm test && npm run build`  
**Constraints**: Zero-float `Decimal` / `BigInt`; parameterized `$1..$N` SQLx; `23505` idempotency rollback+re-query (`200` vs `409`); `FOR UPDATE` locking on `ar_ap_ledger` / `accounting_periods` before inserting `ar_ap_allocations`; `ActiveClient::resolve`; `key={activeClient?.company_id ?? 'none'}`

## Constitution Check

| Principle | Status | Notes |
|---|---|---|
| I. Financial Safety & Zero-Float Guarantee | PASS | Backend uses `rust_decimal::Decimal`; frontend uses `BigInt` (`parseDecimalScaled`). Period lock enforced on FX realization clearing. |
| II. Two-Plane Tenant Isolation & Server-Derived Identity | PASS | `ActiveClient::resolve` + `AuthenticatedUser` on all endpoints; client-scoped UI state keyed by `company_id`. |
| III. Unified Modular Monolith & Explicit Ownership | PASS | Lives in `src/treasury/clearing.rs`, reusing `plan_fx_allocations_in_tx` / `insert_planned_allocations_in_tx` from `src/treasury/allocation.rs`. |
| IV. Backend-First, Contract-Driven & Test-First Delivery | PASS | Backend migration, endpoints, unit tests, and PG integration tests built & verified before frontend clearing UI. |
| V. Vietnamese Statutory Fidelity & Non-Destructive Auditability | PASS | Append-only `ar_ap_allocations`, atomic `audit_logs` (`CLEAR_AR_AP`), TT99/Law 88 terminology (`Cấn trừ công nợ`). |

## Project Structure

### Documentation (this feature)

```text
specs/032-ap-and-debt-clearing/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
└── contracts/
    └── ap-clearing-api.md
```

### Source Code (repository root)

```text
migrations/client/
└── 0025_ar_ap_clearing_runs.sql             # Idempotent clearing run header + payload_hash

src/treasury/
├── mod.rs                                   # Export clearing module & register routes
├── allocation.rs                            # Reuse/expose FX clearing helpers
└── clearing.rs                              # GET unapplied-credits + POST clear + unit tests

tests/
└── treasury_clearing_integration.rs         # Live PG integration test (401, 201->200, 409, 422, 331/131)

frontend/src/
├── api/client.ts                            # UnappliedCreditDto, ClearDebtPayload, treasuryApi methods
└── pages/
    ├── WorkspacePage.tsx                    # SettlementDraft ('AR_RECEIPT' | 'AP_PAYMENT')
    ├── cash/CashBankFormPage.tsx            # Accept SettlementDraft for both 131 & 331
    └── reporting/
        ├── arHelpers.ts                     # Generalize KPI/row helpers for CUSTOMER & SUPPLIER
        ├── PartnerArApDrawer.tsx            # Generalized drawer (replacing CustomerArDrawer)
        ├── DebtClearingTab.tsx              # Standalone Cấn trừ công nợ (131 & 331) UI
        └── ArApSummaryPage.tsx              # AP KPIs + Unpaid Bills tab + DebtClearingTab
```

## Complexity Tracking

No constitution violations. One small migration (`0024_ar_ap_clearing_runs.sql`) is added solely to guarantee idempotent `201 -> 200` / `409` semantics for standalone clearing.
