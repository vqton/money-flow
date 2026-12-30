# Implementation Plan: Service Purchase Voucher (Mua dịch vụ)

**Branch**: `027-service-purchase-voucher` | **Date**: 2026-12-30 | **Spec**: [spec.md](./spec.md)

## Summary

Add a dedicated Service Purchase (`Mua dịch vụ`) backend endpoint (`POST /api/v1/trading/service-purchases`) and 3-tab frontend form (`ServicePurchaseFormPage.tsx` at `/service-purchases/new`) to handle non-inventory vendor bills with exact `Decimal`/`BigInt` arithmetic, supporting both Credit (`331` + `ar_ap_ledger` `INCREASE`) and Immediate Payment (`1111`/`1121`), Decree 123 XML e-invoice import (`INPUT`), and full Period Close & `void_voucher` compatibility.

## Technical Context

**Language/Version**: Rust (2024 edition) backend; TypeScript 5 + React 19 frontend  
**Primary Dependencies**: Actix Web 4, SQLx 0.8 (`PgPool`), `rust_decimal::Decimal`, Ant Design 5 (`vi_VN`), TanStack Query, Vitest  
**Storage**: PostgreSQL 16+ (two-plane DB-per-client architecture; reuses existing `vouchers`, `voucher_lines`, `ar_ap_ledger`, `audit_logs` tables — zero schema migrations needed)  
**Testing**: `cargo test` + `cargo clippy --all-targets -- -D warnings` + `cargo fmt --all --check`; Vitest (`npm test`) + `npm run build` + Live Browser verification  
**Target Platform**: Windows / Linux on-premises runtime  
**Project Type**: Unified Modular Monolith (Rust backend + React/Vite frontend)  
**Performance Goals**: Atomic single-transaction posting (`<100ms` local PG)  
**Constraints**: Zero-float (`Decimal` backend, scaled `BigInt` frontend), server-derived identity, `ActiveClient::resolve`, idempotent retries even after period close, zero inventory side effects  
**Scale/Scope**: 1 new Rust submodule (`src/trading/service_purchases.rs`), route registration in `src/main.rs`, 1 new React page (`frontend/src/pages/trading/ServicePurchaseFormPage.tsx`), client/navigation/permission wiring, unit/integration/Vitest tests

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **I. Financial Safety & Zero-Float Guarantee**: PASS — Uses `rust_decimal::Decimal` in Rust and `BigInt` scaled arithmetic in TypeScript; `post_voucher_with_einvoice_in_tx` enforces double-entry equilibrium (`Dr == Cr > 0`) and `PERIOD_CLOSED`.
- **II. Two-Plane Tenant Isolation & Server-Derived Identity**: PASS — Uses `ActiveClient::resolve` + `AuthenticatedUser` + `X-Client-Context`.
- **III. Unified Modular Monolith & Explicit Ownership**: PASS — Lives in `src/trading/service_purchases.rs`, delegates GL posting to `src/accounting_core/vouchers.rs` (`post_voucher_with_einvoice_in_tx`).
- **IV. Backend-First, Contract-Driven & Test-First Delivery**: PASS — Backend endpoint + contract tests implemented and verified before frontend UI; Vitest uses `renderToStaticMarkup` + mocked `useQuery`.
- **V. Vietnamese Statutory Fidelity & Non-Destructive Auditability**: PASS — Writes atomic `audit_logs`, preserves `01/GTGT` `EInvoiceMeta`, compatible with `void_voucher` (`FULL_REVERSAL`).

## Project Structure

### Documentation (this feature)

```text
specs/027-service-purchase-voucher/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── service-purchase-api.md
└── tasks.md             # Phase 2 output (/speckit-tasks)
```

### Source Code (repository root)

```text
src/
├── trading/
│   ├── mod.rs                 # Export service_purchases submodule
│   └── service_purchases.rs   # New: POST /api/v1/trading/service-purchases + unit tests
└── main.rs                    # Register trading::service_purchases::post_service_purchase

tests/
└── http_smoke.rs              # Integration tests for service purchase (401, 201, 200 replay, 409, 422, void)

frontend/src/
├── api/client.ts              # ServicePurchasePayload, ServicePurchaseResult, tradingApi.postServicePurchase
├── types/navigation.ts        # Add 'ACC-PUR-004' RouteKey
├── utils/permissions.ts       # Add 'ACC-PUR-004' permission mapping
├── pages/
│   ├── WorkspacePage.tsx      # Add breadcrumb, route path '/service-purchases/new', sidebar item 'Mua dịch vụ', render ServicePurchaseFormPage
│   └── trading/
│       ├── ServicePurchaseFormPage.tsx  # New: 3-tab MISA AMIS / FAST Business Service Purchase UI
│       └── TradingForms.test.tsx        # Add DOM behavioral tests for ServicePurchaseFormPage
```

## Complexity Tracking

No Constitution violations. Zero new migrations, zero new dependencies.
