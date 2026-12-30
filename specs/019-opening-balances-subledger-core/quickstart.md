# Quickstart Validation: `019-opening-balances-subledger-core`

## Verification Commands
```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test

# Live PostgreSQL integration test
cargo test --test opening_subledger_integration -- --ignored --nocapture
```
