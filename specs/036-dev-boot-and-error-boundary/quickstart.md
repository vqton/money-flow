# Quickstart Validation (`036-dev-boot-and-error-boundary`)

1. **Rust**: `cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`
2. **Frontend**: `cd frontend && npm test && npm run build`
3. **Launcher**: `.\start.ps1 -CheckOnly` exits 0.
