# Implementation Plan: Fixed Assets Hub Upgrade (`035-fa-hub-upgrade`)

**Branch**: `035-fa-hub-upgrade` | **Date**: 2026-12-31 | **Spec**: [spec.md](file:///d:/money-flow/specs/035-fa-hub-upgrade/spec.md)  
**Input**: Feature specification from `/specs/035-fa-hub-upgrade/spec.md`

## Summary

Upgrade the Fixed Assets (`211`/`214`) & Prepaid Expenses (`242`) module from a basic 2-tab table into a MISA AMIS / Fast Business–grade 5-tab **FA Hub**:
1. **Backend (`src/assets/` + `migrations/client/0027_asset_depreciation_lines.sql`)**:
   - Add append-only `asset_depreciation_lines` table populated inside `depreciate_period` (and included in `backup.rs`).
   - Support optional `opening_accumulated_depreciation` on `POST /api/v1/assets/fixed-assets`.
   - Add `GET /api/v1/assets/fixed-assets/{id}` (asset + depreciation history + disposal) and `PATCH /api/v1/assets/fixed-assets/{id}` (non-financial metadata + `audit_logs` `UPDATE_FIXED_ASSET` + disposed guard).
   - Add `GET /api/v1/assets/depreciation-schedule?period_code=YYYY-MM`.
   - Split `src/assets/mod.rs` into `<500`-line submodules (`mod.rs`, `fixed_assets.rs`, `depreciation.rs`, `disposal.rs`).
2. **Frontend (`frontend/src/pages/assets/` + `WorkspacePage.tsx` + `api/client.ts`)**:
   - 4-card KPI strip (`Tổng Nguyên giá`, `Đã khấu hao lũy kế`, `Giá trị còn lại`, `Đang khấu hao`) using `BigInt` (`parseDecimalScaled`, `formatVnd`).
   - 5-tab FA Hub: `Danh sách TSCĐ` (search + status filter + `Thẻ TSCĐ` Drawer with edit), `Bảng tính khấu hao`, `Ghi giảm / Thanh lý`, `Sổ TSCĐ (S21-DN)` (with print view), and `Chi phí trả trước (242)`.
   - `CreateFixedAssetModal` extended with `Đã khấu hao lũy kế đầu kỳ` (`opening_accumulated_depreciation`).

## Technical Context

- **Language/Version**: Rust 2024 edition (`sqlx 0.8`, `actix-web 4`, `rust_decimal`), TypeScript / React 19 / Ant Design 5 / TanStack Query / Vitest.
- **Primary Dependencies**: PostgreSQL 16+, `rust_decimal::Decimal`, `serde`, `antd`, `vitest`.
- **Storage**: Client DB (`migrations/client/0027_asset_depreciation_lines.sql`, `NUMERIC(18,4)`).
- **Testing**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `tests/assets_hub_integration.rs` (`#[ignore]` PG contract test), `vitest` DOM behavioral tests (`npm test && npm run build`).
- **Constraints**: Zero-float (`Decimal` / `BigInt`), `<500` production lines per `.rs` file, `audit_logs` in same tx, `key={activeClient?.company_id ?? 'none'}` on `<AssetsPrepaidPage>`, `destroyOnHidden` on AntD modals/drawers.

## Constitution Check

- *I. Financial Safety & Zero-Float*: **PASS** — `NUMERIC(18,4)` + `rust_decimal::Decimal` on backend; `BigInt` scaled arithmetic + `stringMode` on frontend.
- *II. Two-Plane Tenant Isolation*: **PASS** — all endpoints resolve via `ActiveClient::resolve` + `company_id` filter.
- *III. Unified Modular Monolith*: **PASS** — modularized under `src/assets/`.
- *IV. Backend-First & Test-First*: **PASS** — migration + Rust unit + PG integration tests before frontend wiring; Vitest DOM tests for all new components.
- *V. Vietnamese Statutory Fidelity*: **PASS** — immutable cost/posted runs, `UPDATE_FIXED_ASSET` audit trail, `Mẫu S21-DN` per TT99/TT133.

## Project Structure

### Documentation (this feature)
```text
specs/035-fa-hub-upgrade/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── fa-hub-api.md
└── tasks.md
```

### Source Code (repository root)
```text
migrations/client/
└── 0027_asset_depreciation_lines.sql

src/
├── assets/
│   ├── mod.rs
│   ├── fixed_assets.rs
│   ├── depreciation.rs
│   └── disposal.rs
├── ops/backup.rs
└── lib.rs

tests/
└── assets_hub_integration.rs

frontend/src/
├── api/client.ts
└── pages/
    ├── WorkspacePage.tsx
    └── assets/
        ├── AssetsPrepaidPage.tsx
        ├── AssetsPrepaidPage.test.tsx
        ├── AssetCardDrawer.tsx
        ├── DepreciationScheduleTab.tsx
        └── AssetRegisterS21Tab.tsx
```
