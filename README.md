# accounting (`money-flow`)

Audit-grade double-entry accounting engine for Vietnamese statutory accounting standards (Law 88/2015/QH13, Circular 99/2025/TT-BTC, Circular 133/2016/TT-BTC).

## Architecture
- **Pattern:** Unified Modular Monolith (`src/`)
- **Backend:** Rust 2024 + Actix Web 4 + SQLx 0.8 (PostgreSQL) + `rust_decimal::Decimal`
- **Two-Plane Database:**
  - Firm Control Plane (`migrations/control/`): provider auth (Argon2id + HTTP-only sessions), client registry, trusted DB resolver, operational audit.
  - Client Accounting Plane (`migrations/client/`): dedicated PostgreSQL database per client (`accounting_client_<mst>`).

## Implemented Phases
- **Phase 1–2:** Engineering Foundation & Firm Control Plane (`src/firm/`)
- **Phase 3:** Client Onboarding (`src/firm/onboarding.rs`)
- **Phase 4–5:** Accounting Foundation & Core Accounting (`src/accounting_core/`)
- **Phase 6:** Cash, Bank, AR & AP (`src/treasury/`)
- **Phase 7:** Trading Operations & Weighted-Average Inventory (`src/trading/`)
- **Phase 8:** Tax & Financial Statements (`src/reporting/`)
- **Phase 9:** Construction & Services (`src/industries/`)
- **Phase 10–12:** Documents, Production Hardening & Readiness (`src/ops/`)
- **Frontend & Screen Design:** React 19 + TypeScript + Vite 6 + Ant Design 5 (`frontend/`, Waves 1–5 + OpenAPI/TS contract `docs/api/`), complete 48-screen design & audit (`docs/design/D01`–`D14`, `docs/audit/`)

## Verification
```powershell
$env:PATH = "D:\rust\cargo\bin;$env:PATH"
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
```
