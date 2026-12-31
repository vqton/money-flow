# Quickstart Validation (`037-vcb-exchange-rate-sync`)

1. **Rust**: `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`
   - Unit tests verify `parse_vcb_payload` (comma stripping, `"-"` -> `None`, `average_rate` exact `Decimal` rounding).
2. **Frontend**: `cd frontend && npm test && npm run build`
   - Vitest tests verify `"Lấy tỷ giá VCB"` button and modal/error states in `CurrenciesTab.test.tsx`.
3. **Live Browser**: Open `/setup/company` -> `Loại tiền & Tỷ giá` -> click `"Lấy tỷ giá VCB"`, pick a recent business date, fetch rates, choose basis, save, and verify rows appear in `Lịch sử Tỷ giá quy đổi theo ngày`.
