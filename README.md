# money-flow

Audit-grade, on-premise double-entry accounting and practice-management engine written in Rust (2024 edition), designed for Vietnamese accounting service firms under **Thông tư 99/2025/TT-BTC**, **Thông tư 133/2016/TT-BTC**, and **Luật Kế toán 88/2015/QH13** (Go-live target: `01/07/2027`).

> **Project Stage:** Clean restart from the verified BRD (`docs/brd/`). Legacy prototype code from `bd7c642` is archived under git tag `legacy/backend-bd7c642`.

## Target Architecture (5-Layer Clean Architecture)

1. **Domain Layer (`src/models.rs`, `src/ledger.rs`):** Pure entities and double-entry / invariant checks (`rust_decimal::Decimal` only; zero I/O).
2. **Application Layer (`src/closing.rs`):** Statutory 4-step period closing engine over `BTreeMap` balance maps.
3. **Persistence Layer (`src/db/`, `src/database.rs`):** SQLite (`rusqlite`) repositories with parameterized queries, non-destructive voiding, and atomic `audit_logs`.
4. **Interface Layer (`src/dto/`, `src/handlers/`, `src/auth.rs`):** Axum 0.8 REST endpoints, OpenAPI specs, payload validation, and server-derived JWT role extractors ([ADR-0003](docs/adr/0003-server-derived-identity.md)).
5. **Cross-Cutting (`src/config.rs`, `src/state.rs`, `src/diagnostics.rs`):** 12-factor environment configuration and `tracing` observability.

## Directory Structure

```text
money-flow/
├── Cargo.toml            # Root Rust crate (2024 edition)
├── src/                  # Rust source skeleton & clean-restart modules
├── docs/
│   ├── ROADMAP.md        # Module implementation roadmap (P0-07 -> GL -> ... -> MIG)
│   ├── brd/              # Business Requirements (00-context .. 16-audit-report) + Official_text/ (42 verified)
│   ├── adr/              # Architecture Decision Records (0001..0004)
│   └── discovery/        # Codebase discovery reports
├── AGENTS.md             # Primary AI agent & architecture invariants
├── CODE_QUALITY_STANDARD.md
├── DEVELOPER_GUIDELINES.md
└── TESTING_STRATEGY.md
```

## Build & Test

Ensure `rustc`/`cargo` (Rust 2024 edition) is on `PATH`:

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Key References

- [AGENTS.md](AGENTS.md) — Source of truth for architecture boundaries and financial safety rules
- [docs/ROADMAP.md](docs/ROADMAP.md) — Dependency-ordered implementation roadmap from BRD
- [DEVELOPER_GUIDELINES.md](DEVELOPER_GUIDELINES.md) — Rust style, VAS docstring template, and PR checklist
- [docs/brd/STATUS.md](docs/brd/STATUS.md) — BRD module status and [16-audit-report.md](docs/brd/16-audit-report.md)
