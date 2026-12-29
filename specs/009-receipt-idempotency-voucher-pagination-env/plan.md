# Implementation Plan: Goods Receipt Idempotency, Voucher Pagination & Env Sync

**Branch**: `009-receipt-idempotency-voucher-pagination-env` | **Date**: 2026-12-28 | **Spec**: [spec.md](./spec.md)

## Summary

Fix 3 verified logic/ops gaps: (1) add `idempotency_key` + `0019_receipt_idempotency.sql` to `POST /api/v1/trading/receipts` (`201 -> 200` replay, `409` payload mismatch, `422` blank key); (2) add `?limit=50&offset=0` (`1..=500`) + `X-Total-Count` to `GET /api/v1/accounting/vouchers` synced with `openapi.yaml` and `VoucherListPage.tsx`; (3) align `.env.example` with `src/config.rs`.

## Technical Context

**Language/Version**: Rust 2024 edition, TypeScript 5 / React 19
**Storage**: Client Plane migration `0019_receipt_idempotency.sql`
**Testing**: `cargo test`, `cargo clippy --all-targets -- -D warnings`, Vitest + `npm run build`
**Constraints**: Check `idempotency_key` before `ensure_open_period`; preserve backwards-compatible `Vec<VoucherDto>` body with `X-Total-Count` header

## Constitution Check

* **I. Financial Safety & Zero-Float:** PASS — receipt value uses `Decimal::round_dp(4)` and idempotency prevents duplicate stock inflation.
* **II. Tenant Isolation:** PASS — `(company_id, idempotency_key)` scoped per client.
* **IV. Backend-First & Contract-Driven:** PASS — `openapi.yaml`, `client.ts`, and `VoucherListPage.tsx` updated together.

## Project Structure

```text
.env.example
migrations/client/0019_receipt_idempotency.sql
docs/api/openapi.yaml
src/
├── trading/mod.rs                  # GoodsReceiptRequest.idempotency_key + replay/conflict logic
└── accounting_core/vouchers.rs     # ListVouchersQuery (limit, offset) + X-Total-Count header
tests/
└── trading_gl_integration.rs       # Receipt idempotency check (or dedicated unit/integration tests)
frontend/src/
├── api/client.ts                   # glApi.listVouchersPage(limit, offset)
└── pages/gl/VoucherListPage.tsx    # Server-side AntD Table pagination
```
