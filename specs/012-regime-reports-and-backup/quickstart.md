# Quickstart Validation: 012-regime-reports-and-backup

## Verification Commands
```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo test --test regime_reports_and_backup_integration -- --ignored
```

## Validation Scenarios
1. **Regime-Aware Reports & BCTC XML:** Onboard `TT133_2016` and `TT99_2025` clients, post balanced vouchers, verify `balance-sheet` returns `form_code = "B01a-DNN"` vs `"B 01-DN"` and `htkk/bctc` emits `<maTKhai>BCTC_TT133</maTKhai>` vs `BCTC_TT99`.
2. **Annual `03/TNDN` & `05/QTT-TNCN` XML:** Post revenue/expense/CIT + payroll run in `2026`, export `GET /api/v1/reports/htkk/cit-03tndn?year=2026` and `GET /api/v1/reports/htkk/pit-05qtt?year=2026`, verify XML tags and totals.
3. **Verifiable Backup & Restore:** Export `POST /api/v1/ops/backup`, verify `POST /api/v1/ops/backup/verify` (`valid: true`), tamper 1 byte -> `valid: false`, restore into fresh empty client DB with matching MST -> `200`, and verify cross-MST or tampered restore returns `422`.
