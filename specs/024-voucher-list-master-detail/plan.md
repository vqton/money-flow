# Implementation Plan: Danh sách chứng từ Master-Detail (`024-voucher-list-master-detail`)

**Branch**: `024-voucher-list-master-detail` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/024-voucher-list-master-detail/spec.md)

## File Map

- `src/accounting_core/vouchers.rs` (or `voucher_detail.rs` if >500 prod lines — note `vouchers.rs` is ~1500 lines, so put `get_voucher_detail` in `src/accounting_core/voucher_detail.rs` to respect `AGENTS.md §6` <= 500 prod lines!): `VoucherDetailDto`, `VoucherDetailLineDto`, `get_voucher_detail`.
- `src/accounting_core/mod.rs` & `src/lib.rs`: Export `voucher_detail` and register `get_voucher_detail`.
- `docs/api/openapi.yaml`: Document `GET /accounting/vouchers/{id}`.
- `tests/receipt_and_pagination_integration.rs` (or `tests/voucher_detail_integration.rs`): Assert `401`, `200` detail lines, `404`.
- `frontend/src/api/client.ts`: Add `VoucherDetailDto`, `glApi.getVoucher(id)`.
- `frontend/src/pages/gl/VoucherListPage.tsx` & `VoucherListPage.test.tsx`: Master-Detail UI + Vitest DOM tests.
