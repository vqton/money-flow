# Quickstart Validation: 011-ledger-completeness-fx

## Prerequisites
- Local PostgreSQL running on `127.0.0.1:5432` (`dev/123456`).
- Rust toolchain in `D:\rust\cargo\bin`.

## Verification Commands
```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo test --test ledger_completeness_fx_integration -- --ignored
```

## Validation Scenarios
1. **Subledger Reversal:** Post a goods receipt & a project WIP cost -> void both -> verify contra `inventory_movements` / `project_costs`, GL `156` / `154` match subledgers (`0.0000` diff), and voiding an issued receipt fails with `422`.
2. **Fixed Asset Disposal:** Create asset -> depreciate 1 period -> dispose via `POST /api/v1/assets/{id}/dispose` with proceeds & VAT -> verify `201`, replay `200`, conflict `409`, `211`/`214`/`811`/`711`/`3331` balanced, and next period depreciation skips the asset.
3. **Multi-Currency Settlement FX:** Post USD customer invoice (`@ 25,000`) -> record USD receipt (`@ 25,500`) allocating full invoice -> verify `131` clears to `0.0000`, `515` books `+500/USD` gain, and supplier payment at higher rate books `635` loss.
