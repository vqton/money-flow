# Implementation Plan: UOM Lifecycle, Currency Exchange Rates & Statutory Tax Reference

**Branch**: `034-uom-currency-tax-setup` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/034-uom-currency-tax-setup/spec.md)
**Input**: Feature specification from `specs/034-uom-currency-tax-setup/spec.md`

## Summary

Deliver UOM lifecycle management, client-scoped Currency & Daily Exchange Rates, Read-only Statutory Tax Reference, and Admin Tax Policy timeline polish:
- **Backend (`migrations/client/0027_exchange_rates.sql` + `src/treasury/master_data.rs` + `src/lib.rs`)**:
  - Add `PATCH /api/v1/accounting/uoms/{id}` to update `name` and/or `is_active` (`Ngừng sử dụng` / `Kích hoạt lại`) with atomic `audit_logs` (`UPDATE_UOM`).
  - Add `exchange_rates` table (`company_id`, `currency_code`, `effective_date`, `rate NUMERIC(18,6) > 0`, `UNIQUE (company_id, currency_code, effective_date)`) + `GET /api/v1/accounting/exchange-rates` and `POST /api/v1/accounting/exchange-rates` (upsert by `(company_id, currency_code, effective_date)` with `audit_logs`).
- **Frontend (`frontend/src/`)**:
  - **`WarehousesPage.tsx`**: Add `Đơn vị tính (ĐVT)` tab (`UomTab.tsx`) with search, Create/Edit modal, and `Ngừng sử dụng` / `Kích hoạt lại` toggle.
  - **`CompanySetupPage.tsx`**: Add `Loại tiền & Tỷ giá` (`CurrenciesTab.tsx`) and `Biểu thuế GTGT & TNCN` (`TaxReferenceTab.tsx`) tabs alongside `Thông tin Doanh nghiệp & Chế độ`.
  - **`FirmSettingsPage.tsx`**: Add `Xem hiệu lực tại ngày` (`as_of` filter), 3 active summary cards (`VAT_REDUCED_RATE`, `PIT_PERSONAL_DEDUCTION`, `CIT_RATE`), and status tags (`Đang hiệu lực`, `Hết hiệu lực`, `Sắp áp dụng`).

## Technical Context

**Language/Version**: Rust (2024 edition) + TypeScript 5.x / React 19  
**Primary Dependencies**: Actix Web 4, SQLx 0.8, `rust_decimal::Decimal`, Ant Design 5 (`vi_VN`), TanStack Query, Vitest  
**Storage**: PostgreSQL 16+ (`migrations/client/0027_exchange_rates.sql`, existing `uoms` table, existing `statutory_policy_params` in control DB)  
**Testing**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all --check`, live PG integration test (`-- --ignored`), `cd frontend && npm test && npm run build`  
**Constraints**: Zero-float `Decimal` (`NUMERIC(18,6)` for `rate > 0`) and `BigInt` (`parseDecimalScaled` / `formatScaledDecimal`); non-destructive UOM deactivation; `ActiveClient::resolve`; `key={activeClient?.company_id ?? 'none'}` on client-scoped pages; `forceRender: true` / `destroyOnClose` on drawers/modals

## Constitution Check

| Principle | Status | Notes |
|---|---|---|
| I. Financial Safety & Zero-Float Guarantee | PASS | Exchange rates stored as `NUMERIC(18,6)` (`Decimal > 0`) and validated client-side via `parseDecimalScaled` (`BigInt`). |
| II. Two-Plane Tenant Isolation & Server-Derived Identity | PASS | `uoms` & `exchange_rates` scoped by `company_id` via `ActiveClient::resolve`; `policy_params` remains `ADMIN`-only in Firm plane. |
| III. Unified Modular Monolith & Explicit Ownership | PASS | UOM & Exchange Rate endpoints live in `src/treasury/master_data.rs`. |
| IV. Backend-First, Contract-Driven & Test-First Delivery | PASS | Migration, `PATCH /uoms/{id}`, `GET/POST /exchange-rates`, and PG integration test built before frontend tabs. |
| V. Vietnamese Statutory Fidelity & Non-Destructive Auditability | PASS | UOMs are deactivated (`is_active = FALSE`), never deleted; `audit_logs` written atomically; statutory tax tiers stay read-only. |

## Project Structure

### Documentation (this feature)

```text
specs/034-uom-currency-tax-setup/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
└── contracts/
    └── uom-currency-tax-api.md
```

### Source Code (repository root)

```text
migrations/client/
└── 0027_exchange_rates.sql                  # Client-scoped daily FX rates table

src/
├── lib.rs                                   # Register PATCH /uoms/{id} and GET/POST /exchange-rates
└── treasury/
    └── master_data.rs                       # UOM PATCH + ExchangeRate CRUD + unit tests

tests/
└── master_setup_integration.rs              # Live PG integration test (401, UOM PATCH, FX rate upsert, 422)

frontend/src/
├── api/client.ts                            # ExchangeRateDto, UpsertExchangeRateRequest, mdmApi methods
└── pages/
    ├── mdm/
    │   ├── UomTab.tsx                       # UOM search, create/edit modal, deactivate toggle
    │   ├── UomTab.test.tsx                  # DOM behavioral tests
    │   └── WarehousesPage.tsx               # Add Kho hàng + Đơn vị tính (ĐVT) tabs
    ├── setup/
    │   ├── CurrenciesTab.tsx                # Currency config + daily exchange rates table & modal
    │   ├── CurrenciesTab.test.tsx           # DOM behavioral tests
    │   ├── TaxReferenceTab.tsx              # Read-only VAT (01/GTGT) + PIT brackets reference
    │   ├── TaxReferenceTab.test.tsx         # DOM behavioral tests
    │   ├── CompanySetupPage.tsx             # 3-tab Setup Hub
    │   └── CompanySetupPage.test.tsx        # Updated DOM tests
    └── firm/
        ├── FirmSettingsPage.tsx             # as_of filter, 3 active summary cards, status tags
        └── FirmSettingsPage.test.tsx        # Updated DOM tests
```

## Complexity Tracking

No constitution violations.
