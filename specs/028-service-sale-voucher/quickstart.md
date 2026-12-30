# Quickstart Validation: Service Sale Voucher (Bán dịch vụ)

**Feature**: `028-service-sale-voucher` | **Date**: 2026-12-30

1. **Backend**: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo test --test trading_gl_integration service_sale_credit_cash_idempotency_and_void_roundtrip -- --ignored`.
2. **Frontend**: `npm test` + `npm run build` in `frontend/`.
3. **Live Browser**: Navigate to `Nghiệp vụ hàng ngày` -> `Bán dịch vụ` (`/service-sales/new`), post a `CREDIT` service sale (`5113` + `3331` / `131`), verify `201 Created` and summary totals.
