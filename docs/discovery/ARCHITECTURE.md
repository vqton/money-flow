> **Superseded by [docs/BASELINE.md](../BASELINE.md) (state as of 2026-12-07).**

# Architecture Documentation (`money-flow`)

**Discovery Date:** `2026-12-07`

---

## 1. Current System Architecture (`VERIFIED` on Disk)

In the active working tree (`D:\money-flow`), the application is a single-file Rust binary (`src/main.rs:1-3`) with no internal modules, no database layer, and no HTTP server (`VERIFIED`).

```mermaid
flowchart LR
    CLI["src/main.rs (println! Hello, world!)"]
    Cargo["Cargo.toml (rust_decimal 1.43.0, serde 1.0.229, uuid 1.29.3)"]
    Cargo -.-> CLI
```

---

## 2. Specified Target Architecture (`AGENTS.md` & `docs/brd/`)

Per `AGENTS.md:27-68` and `docs/brd/02-foundation.md`, the intended architecture is an **on-premise modular layered monolith** in Rust:

```mermaid
flowchart TB
    Interface["Interface Layer (Axum 0.8: handlers/, dto/, auth.rs)"]
    App["Application Workflow (closing.rs over BTreeMap)"]
    Domain["Domain Layer (models.rs, ledger.rs — zero I/O)"]
    Persistence["Persistence Layer (database.rs, db/*.rs — SQLite + audit_logs)"]
    Cross["Cross-Cutting (config.rs, state.rs, diagnostics.rs)"]

    Interface --> App
    Interface --> Domain
    Interface --> Persistence
    App --> Domain
    Persistence --> Domain
    Cross --> Interface
    Cross --> Persistence
```

---

## 3. Layer Boundaries & Dependency Rules (`VERIFIED`: `AGENTS.md:29-68`)

| Layer | Planned Modules | Strict Boundary Rule |
|---|---|---|
| Domain | `models.rs`, `ledger.rs` | Must **NEVER** import `axum`, `rusqlite`, or any I/O crate (`AGENTS.md:29`). |
| Application | `closing.rs` | Receives `BTreeMap` balance maps; no `Connection` handle (`AGENTS.md:30, 56`). |
| Persistence | `database.rs`, `db/*.rs` | Parameterized SQL (`rusqlite::params![]`) only; atomic `BEGIN..COMMIT` with `audit_logs` (`AGENTS.md:31, 57-58, 76`). |
| Interface | `dto/*.rs`, `handlers/*.rs`, `auth.rs` | Validates payloads, maps `AccountingError` -> `ApiError`, enforces RBAC (`AGENTS.md:32, 60-63`). |
| Composition / Config | `main.rs`, `state.rs`, `config.rs`, `diagnostics.rs` | Wires dependencies from env vars (`HOST`, `PORT`, `DATABASE_PATH`, `BACKUP_DIR`, `JWT_SECRET`). |

---

## 4. Clean Restart Baseline (`ADR-0004`)

Legacy prototype code from `bd7c642` is preserved under git tag `legacy/backend-bd7c642` and removed from the working tree. New implementation proceeds directly from `docs/brd/` in `src/` following [ROADMAP.md](../ROADMAP.md).
