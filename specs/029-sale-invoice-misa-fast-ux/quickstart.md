# Quickstart Validation: Multi-Line Sales Invoice

1. `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo test --test trading_gl_integration sale_invoice_multiline_credit_cash_idempotency_and_stock_guard -- --ignored`.
2. `cd frontend && npm test && npm run build`.
3. Live Browser: `/sales/new` — verify 3 tabs, multi-line `2 x item1 + 1 x item2`, `201 Created` response.
