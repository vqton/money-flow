# Quickstart Validation: Inventory Module UX

1. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo test --test trading_gl_integration inventory_balances_and_multiline_voucher_roundtrip -- --ignored`.
2. `cd frontend && npm test && npm run build`.
3. Live Browser: `/inventory` (2 tabs + KPIs), `/inventory/new` (multi-line Receipt/Issue/Transfer with live stock-on-hand).
