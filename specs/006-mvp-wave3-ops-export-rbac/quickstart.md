# Quickstart: Verify 006-mvp-wave3-ops-export-rbac

1. **Backend gates:**
   ```powershell
   $env:PATH = "D:\rust\cargo\bin;$env:PATH"
   cargo fmt --all --check; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
   cargo clippy --all-targets -- -D warnings; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
   cargo test
   ```
2. **Frontend gates:**
   ```powershell
   cd frontend
   npm test
   npm run build
   ```
