# Quickstart & Verification: Wave 10.16b

Run all commands sequentially from `D:\money-flow` with Rust on `PATH`:

```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --test ar_ap_allocation_integration -- --ignored
cargo test --test trading_gl_integration -- --ignored
cargo test --test db_integrity -- --ignored
cargo test --test sales_return_integration -- --ignored
cargo test --test period_closing_integration -- --ignored
cargo test --test reporting_integration -- --ignored
```
