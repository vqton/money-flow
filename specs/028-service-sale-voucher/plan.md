# Implementation Plan: Service Sale Voucher (Bán dịch vụ)

**Branch**: `028-service-sale-voucher` | **Date**: 2026-12-30 | **Spec**: [spec.md](./spec.md)

## Summary

Add `POST /api/v1/trading/service-sales` in `src/trading/service_sales.rs` and `ServiceSaleFormPage.tsx` at `/service-sales/new` (`ACC-SAL-004`) to record non-inventory service revenue invoices (`Dr 131*` + `ar_ap_ledger` `CUSTOMER` `INCREASE`, or `Dr 111*`/`112*`, `Cr 5113/5111/711 + 3331/33311`), supporting Decree 123 `OUTPUT` XML e-invoice import, idempotency, `PERIOD_CLOSED`, and `void_voucher` reversal.

## Technical Context

**Language/Version**: Rust (2024 edition) + TypeScript 5 + React 19  
**Primary Dependencies**: Actix Web 4, SQLx 0.8 (`PgPool`), `rust_decimal::Decimal`, Ant Design 5 (`vi_VN`), TanStack Query, Vitest  
**Storage**: PostgreSQL 16+ (zero new migrations; reuses `vouchers`, `voucher_lines`, `ar_ap_ledger`, `audit_logs`)  
**Testing**: `cargo test` + `cargo clippy --all-targets -- -D warnings` + `cargo fmt --all --check`; Vitest + `npm run build` + Live Browser verification

## Constitution Check

- **I–V**: PASS — Exact `Decimal`/`BigInt`, `ActiveClient::resolve`, `post_voucher_with_einvoice_in_tx`, `0` inventory movements, `audit_logs`, `void_voucher` compatible.

## Project Structure

- `src/trading/service_sales.rs`, `src/trading/mod.rs`, `src/lib.rs`, `tests/trading_gl_integration.rs`
- `frontend/src/api/client.ts`, `frontend/src/components/AppShell.tsx`, `frontend/src/pages/WorkspacePage.tsx`, `frontend/src/pages/trading/ServiceSaleFormPage.tsx`, `frontend/src/pages/trading/TradingForms.test.tsx`
