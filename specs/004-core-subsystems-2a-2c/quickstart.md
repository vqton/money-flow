# Quickstart & Verification: Chặn 2 (2A..2C)

```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --test subsystems_2a_2c_integration -- --ignored
```
