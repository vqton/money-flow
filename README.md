# money-flow

Audit-grade, on-premise double-entry accounting and practice-management engine written in Rust (2024 edition), designed for Vietnamese accounting service firms under **Thông tư 99/2025/TT-BTC**, **Thông tư 133/2016/TT-BTC**, and **Luật Kế toán 88/2015/QH13** (Go-live target: `01/07/2027`).

## Architecture (5-Layer Clean Architecture)

1. **Domain Layer (`backend/src/models.rs`, `backend/src/ledger.rs`):** Pure entities and double-entry / invariant checks (`rust_decimal::Decimal` only; zero I/O).
2. **Application Layer (`backend/src/closing.rs`):** Statutory 4-step period closing engine over `BTreeMap` balance maps.
3. **Persistence Layer (`backend/src/db/`, `backend/src/database.rs`):** SQLite (`rusqlite`) repositories with parameterized queries, non-destructive voiding, and atomic `audit_logs`.
4. **Interface Layer (`backend/src/dto/`, `backend/src/handlers/`, `backend/src/auth.rs`):** Axum 0.8 REST endpoints, OpenAPI specs, payload validation, and role extractors.
5. **Cross-Cutting (`backend/src/config.rs`, `backend/src/state.rs`, `backend/src/diagnostics.rs`):** 12-factor environment configuration and `tracing` observability.

## Directory Structure

```text
money-flow/
├── backend/              # Rust backend crate (Axum 0.8 + SQLite)
├── docs/
│   ├── brd/              # Business Requirements (00-context .. 16-audit-report) + Official_text/ (42 verified)
│   ├── adr/              # Architecture Decision Records
│   ├── plan/             # Implementation roadmap, tasks, and capability assessment
│   └── discovery/        # Codebase discovery reports (2026-12-07)
├── AGENTS.md             # Primary AI agent & architecture invariants
├── CODE_QUALITY_STANDARD.md
├── DEVELOPER_GUIDELINES.md
└── TESTING_STRATEGY.md
```

## Build & Test

Ensure `rustc`/`cargo` (Rust 2024 edition) is on `PATH`:

```powershell
cargo test --manifest-path backend/Cargo.toml
cargo clippy --manifest-path backend/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path backend/Cargo.toml --check
```

> **Current Status (`2026-12-07`):** `backend/` was restored from `HEAD` (`bd7c642`) and currently fails to compile (`12` errors in `backend (lib)`); see [CONFLICT_RESOLUTION.md](docs/CONFLICT_RESOLUTION.md).

## Key References

- [AGENTS.md](AGENTS.md) — Source of truth for architecture boundaries and financial safety rules
- [DEVELOPER_GUIDELINES.md](DEVELOPER_GUIDELINES.md) — Rust style, VAS docstring template, and PR checklist
- [docs/brd/STATUS.md](docs/brd/STATUS.md) — BRD module status and [16-audit-report.md](docs/brd/16-audit-report.md)
