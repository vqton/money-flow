# Quickstart: Verify 008-statutory-policy-params

1. **Backend:**
   ```powershell
   $env:PATH = "D:\rust\cargo\bin;$env:PATH"
   cargo fmt --all --check; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
   cargo clippy --all-targets -- -D warnings; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
   cargo test
   ```
2. **Frontend:**
   ```powershell
   cd frontend; npm test; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; npm run build
   ```
3. **Demo Seeder:**
   ```powershell
   cargo run --bin seed_demo_company
   ```
