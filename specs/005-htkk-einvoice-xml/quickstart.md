# Quickstart: Verify 005-htkk-einvoice-xml

1. **Backend unit & integration tests:**
   ```powershell
   $env:PATH = "D:\rust\cargo\bin;$env:PATH"
   cargo test --lib htkk
   cargo test --lib einvoice
   cargo fmt --all --check; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
   cargo clippy --all-targets -- -D warnings; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
   cargo test
   ```
2. **Frontend Vitest & build:**
   ```powershell
   cd frontend
   npm test
   npm run build
   ```
3. **Manual E2E smoke:**
   - Upload a TT 78/2021 `<HDon>` `.xml` on Purchase Form (`Lập Hóa đơn Mua`) -> verify supplier, serial, invoice no, lines, and VAT pre-fill.
   - Click `Xuất XML HTKK` on `Thuế GTGT & TNDN` -> download `01_GTGT_<MST>_<period>.xml`.
   - Click `Xuất XML HTKK BCTC` on `Báo cáo Tài chính` -> download `BCTC_<MST>_<as_of>.xml`.
