# accounting (`money-flow`)

Audit-grade double-entry accounting engine for Vietnamese accounting service providers and client companies (Law 88/2015/QH13, Circular 99/2025/TT-BTC, Circular 133/2016/TT-BTC).

## Architecture & Stack
- **Architecture:** Unified Modular Monolith (`src/firm/`, `src/accounting_core/`, `src/treasury/`)
- **Backend:** Rust (2024 edition), Actix Web 4, SQLx 0.8 (`mysql` / MariaDB), `rust_decimal`
- **Database:** Two-plane MariaDB (`accounting_control` + dedicated `accounting_client_<mst>` per client)
- **Migrations:** `migrations/control/` and `migrations/client/`

## Implemented Phases
- **Phase 1 — Foundation:** `Cargo.toml`, config, `ApiError`, `/health`, double-entry invariant validator.
- **Phase 2 — Firm Control Plane:** Argon2id auth + HTTP-only session cookies, client registry (MST), trusted DB resolver, operational audit.
- **Phase 3 — Client Onboarding:** Client DB provisioning, embedded client migrations, regime/fiscal-year activation.
- **Phase 4 — Accounting Foundation:** Cached `ActiveClient` pool resolver, company profile, Chart of Accounts (CRUD + `TT99_2025`/`TT133_2016` seed), accounting periods.
- **Phase 5 — Core Accounting:** Atomic voucher posting, period lock, gapless numbering, non-destructive voiding, immutable `audit_logs`, GL trial balance.
- **Phase 6 — Cash, Bank, AR & AP:** Customers, suppliers, bank accounts, AR/AP subledger reconciliation.

## Commands
```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo run
```

## Documentation
- [`docs/`](docs/) — BRDs, ADRs, specs, and regulatory registers.
- [`AGENTS.md`](AGENTS.md) & [`GEMINI.md`](GEMINI.md) — Engineering Constitution and workflow rules.
