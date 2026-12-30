# Implementation Plan: Customer & Supplier Master Details + VietQR Tax Code Auto-Fill

**Branch**: `033-partner-master-vietqr` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/033-partner-master-vietqr/spec.md)
**Input**: Feature specification from `specs/033-partner-master-vietqr/spec.md`

## Summary

Upgrade Customer (`131`) and Supplier (`331`) master data with full SME attributes, edit support, and 1-click VietQR Tax Code (`MST`) auto-fill:
- **Backend (`migrations/client/0026_partner_details.sql` + `src/treasury/partners.rs` + `src/treasury/mod.rs`)**:
  - Extend `customers` and `suppliers` with `short_name`, `province`, `ward_street`, `partner_group`, `payment_term_days`, `credit_limit` (`NUMERIC(18,4)`), `bank_account`, `bank_name`, `bank_branch`, `contact_name`, `contact_title`, `phone`, `email`, and `notes`.
  - Keep `CreatePartnerRequest` backwards-compatible (`#[serde(default)]` on all new fields) so existing callers/tests pass unchanged.
  - Add `PATCH /api/v1/treasury/customers/{id}` and `PATCH /api/v1/treasury/suppliers/{id}` with atomic `audit_logs` (`UPDATE_CUSTOMER` / `UPDATE_SUPPLIER`).
- **Frontend (`frontend/src/`)**:
  - **`vietqr.ts`**: Pure `lookupVietQrBusiness(taxCode)` helper calling `https://api.vietqr.io/v2/business/{taxCode}` with 5s `AbortController` timeout, MST format validation (`10` or `13` digits), and `splitVietnameseAddress(address)` into 2-level (`province`, `wardStreet`).
  - **`PartnerFormDrawer.tsx`**: 3-tab Create/Edit Drawer (`Thông tin chung` + `[Tra cứu MST (VietQR)]`, `Công nợ & Ngân hàng` with `BigInt` `credit_limit`, `Liên hệ & HĐĐT`).
  - **`PartnersPage.tsx`**: Add `Tỉnh / Thành phố`, `Email HĐĐT`, search box (`Mã / Tên / MST`), and `[Sửa]` row action.

## Technical Context

**Language/Version**: Rust (2024 edition) + TypeScript 5.x / React 19  
**Primary Dependencies**: Actix Web 4, SQLx 0.8, `rust_decimal::Decimal`, Ant Design 5 (`vi_VN`), TanStack Query, Vitest  
**Storage**: PostgreSQL 16+ (`migrations/client/0026_partner_details.sql`)  
**Testing**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all --check`, live PG integration test (`-- --ignored`), `cd frontend && npm test && npm run build`  
**Constraints**: Zero-float `Decimal` / `BigInt` (`credit_limit >= 0`); 2-level VN address (`province` + `ward_street`); zero new Rust HTTP dependencies (VietQR fetched client-side with graceful offline fallback); `key={activeClient?.company_id ?? 'none'}`

## Constitution Check

| Principle | Status | Notes |
|---|---|---|
| I. Financial Safety & Zero-Float Guarantee | PASS | `credit_limit` stored as `NUMERIC(18,4)` (`Decimal`) and validated via `parseDecimalScaled` (`BigInt`). |
| II. Two-Plane Tenant Isolation & Server-Derived Identity | PASS | All `customers`/`suppliers` queries scoped by `company_id` via `ActiveClient::resolve`; `PATCH` updates `WHERE company_id = $1 AND id = $2`. |
| III. Unified Modular Monolith & Explicit Ownership | PASS | Extracted into focused `src/treasury/partners.rs` (keeping `src/treasury/mod.rs` cohesive). |
| IV. Backend-First, Contract-Driven & Test-First Delivery | PASS | Migration, `PATCH` endpoints, and PG integration tests verified before frontend drawer wiring. |
| V. Vietnamese Statutory Fidelity & Non-Destructive Auditability | PASS | 2-level VN address (`Tỉnh/Thành phố` + `Phường/Xã, Đường, Số nhà`), Decree 123 e-invoice email, atomic `audit_logs`. |

## Project Structure

### Documentation (this feature)

```text
specs/033-partner-master-vietqr/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── checklists/
│   └── requirements.md
└── contracts/
    └── partner-master-api.md
```

### Source Code (repository root)

```text
migrations/client/
└── 0026_partner_details.sql                 # Extend customers & suppliers with 14 master fields

src/treasury/
├── mod.rs                                   # Wire partners submodule
└── partners.rs                              # Create/List/Patch customers & suppliers + unit tests

tests/
└── partner_master_integration.rs            # Live PG integration test (401, 201, PATCH, 422, 404)

frontend/src/
├── api/
│   ├── client.ts                            # Extended PartnerDto, Create/UpdatePartnerRequest, mdmApi.update*
│   └── vietqr.ts                            # lookupVietQrBusiness + splitVietnameseAddress + unit tests
└── pages/mdm/
    ├── PartnerFormDrawer.tsx                # 3-tab Create/Edit drawer + VietQR lookup
    ├── PartnerFormDrawer.test.tsx           # DOM behavioral tests
    ├── PartnersPage.tsx                     # Search, Tỉnh/TP, Email HĐĐT, [Sửa]
    └── PartnersPage.test.tsx                # Updated DOM behavioral tests
```

## Complexity Tracking

No constitution violations. Zero new Cargo or npm dependencies added.
