# Quickstart Validation: Resolve Demo & Statutory Bugs (`010-resolve-demo-bugs`)

## 1. Backend & Statutory Gate
```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo test -- --include-ignored --test-threads=1
```

## 2. Dual-Company Demo Gate (`TT99_2025` + `TT133_2016` with Sales Return)
```powershell
cargo run --bin demo_gate
```
Expected: Both `0000000099/TT99_2025` and `0000000133/TT133_2016` run `sales-returns` (`521` vs `5111`) and pass all invariants (`GATE PASS`).

## 3. Standalone Demo Seeder (API-Driven)
```powershell
cargo run --bin seed_demo_company
```
Expected: Seeds `0109998888` through validated Actix service/API paths without raw SQL accounting inserts.

## 4. Frontend & Live Browser Gate
```powershell
Set-Location d:\money-flow\frontend
npm test
npm run build
```
Then verify on `http://localhost:5173` (`admin_dev` / `DevPass@2026`, `0000000099`):
- General Ledger (`/general-ledger`): COA selector populated, rows match Trial Balance.
- Purchases (`/purchases`): Posted purchase invoices listed.
- Audit Log (`/audit`): Recorded audit entries listed.
- Construction (`/construction`) & Services (`/services`): Accessible from nav with `DA-2026-01` & `HD-DV-2026-01`.
- Reports (`/reports` -> `Lưu chuyển tiền tệ`): Live `B 03-DN` data rendered.
- Dashboard (`/` at `1280x800`): Zero KPI or header text overflow/clipping.
