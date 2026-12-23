# Quickstart & Verification: Chặn 1

```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --test reporting_integration -- --ignored
cargo test --test period_closing_integration -- --ignored
```
