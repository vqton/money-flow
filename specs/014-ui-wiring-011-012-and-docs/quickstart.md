# Quickstart Validation Guide: `014-ui-wiring-011-012-and-docs`

## Prerequisites
- PostgreSQL running locally with control + demo client databases (`0109998888` `TT99_2025`, `0106661133` `TT133_2016`).
- Node.js + npm dependencies installed in `frontend/`.
- Rust toolchain available for backend & `cargo test` verification.

## Automated Verification Commands
```powershell
# 1. Frontend behavioral tests & production build
cd d:\money-flow\frontend
npm test
npm run build

# 2. Backend format, clippy, and unit/integration tests (sequential)
cd d:\money-flow
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## End-to-End UI Scenarios (via Live Browser or `npm run dev:all`)
1. **Asset Disposal (`ACC-AST-001`):** Open Fixed Assets, trigger disposal on an active asset in an open period with proceeds + VAT, confirm asset status becomes `DISPOSED` and disposal appears in disposal history.
2. **Multi-Currency Settlement (`ACC-CSH-001`):** Open Cash/Bank Receipt or Payment, select `USD` and a positive `exchange_rate`, match a `USD` open invoice, submit, and confirm clean posting without rounding errors.
3. **Regime Reports & Annual Tax XML (`ACC-REP-001`, `ACC-TAX-001`):** Switch between `0109998888` (`TT99/2025` -> `B 01-DN`) and `0106661133` (`TT133/2016` -> `B01a-DNN`), then download `03/TNDN` and `05/QTT-TNCN` XML for `2026`.
4. **Admin Client Backup (`FIRM-OPS-001`):** Sign in as admin, export client backup JSON bundle, run SHA-256 verification, and confirm non-admin users cannot access backup/restore actions.
5. **Docs & CI:** Verify `README.md` lists `011`–`014` features and GitHub Actions CI passes on the pushed commit.
