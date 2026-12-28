# Quickstart: Verify 007-cli-user-management

```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --all --check; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo clippy --all-targets -- -D warnings; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --lib user_cli

# Smoke test against local PostgreSQL Control Plane:
echo "StrongPass@2026" | cargo run --bin user_admin -- create-user --username ops_admin --full-name "Ops Admin" --role ADMIN --password-stdin
cargo run --bin user_admin -- list-users --json
cargo run --bin user_admin -- revoke-sessions --username ops_admin
```
