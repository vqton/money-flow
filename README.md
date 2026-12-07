# money-flow

Audit-grade, on-premise double-entry accounting and practice-management engine written in Rust (2024 edition), designed for Vietnamese accounting service firms under **Thông tư 99/2025/TT-BTC**, **Thông tư 133/2016/TT-BTC**, and **Luật Kế toán 88/2015/QH13** (Go-live target: `01/07/2027`).

> **Project Stage:** Clean restart from the verified BRD (`docs/brd/`). Legacy prototype code from `bd7c642` is archived under git tag `legacy/backend-bd7c642`.

## Target Architecture (Hybrid Modular Monolith — [ADR-0005](docs/adr/0009-hybrid-architecture.md))

```text
[React + TS + AntD + TanStack Query (PWA default / Tauri 2 if Decision #7)]
        │  Mode A (Online HTTPS)              │  Mode B (Offline Encrypted Drafts)
        ▼                                     ▼  (Command Outbox -> Inbox Sync)
apps/server (Axum 0.8 + Tokio) ──► crates/modules/* (Pure Domain + Application + Ports)
        │                                     │
        ▼                                     ▼
crates/infrastructure/ (Argon2id + Sessions, Single-Writer rusqlite Actors, Backup, Sync)
        ├── registry.db          (users, clients, assignments, sessions, sync devices)
        └── clients/{id}.db      (1 SQLite WAL DB per client company + company_id guard)
```

1. **Domain & Application (`crates/shared`, `crates/modules/*`):** Pure entities, double-entry checks (`rust_decimal::Decimal` only; zero I/O), and port traits.
2. **Infrastructure (`crates/infrastructure/*`):** `rusqlite` single-writer actors (`BEGIN IMMEDIATE`, `synchronous=FULL`, `foreign_keys=ON`), Online Backup API / `VACUUM INTO`, Argon2id + server-side sessions ([ADR-0003](docs/adr/0003-server-derived-identity.md)), and idempotent command sync.
3. **Server (`apps/server`):** Axum 0.8 REST API, static/PWA serving, and composition root.

> **Deployment Note:** On-premise local server (`DATA_DIR` on local disk; **never** place SQLite files on a network share). E-invoice and bank/tax integrations operate online-only.

## Directory Structure (Target Workspace)

```text
money-flow/
├── apps/server/              # Axum composition root & HTTP server
├── crates/
│   ├── shared/               # Money, dates, IDs, errors, common traits
│   ├── infrastructure/       # database, authentication, authorization, backup, synchronization, logging
│   └── modules/              # 13 BRD-mapped domain modules (see docs/architecture/STRUCTURE.md)
├── migrations/
│   ├── registry/             # Central registry.db migrations
│   └── client/               # Per-client DB migrations (schema_version tracked)
├── frontend/                 # React + TypeScript + Ant Design + TanStack Query (PWA)
├── tests/                    # unit, integration, accounting, isolation, synchronization
├── docs/
│   ├── architecture/         # STRUCTURE.md, POC-PLAN.md
│   ├── ROADMAP.md            # P0 POC -> P1..P9 (Go-live 01/07/2027)
│   ├── OWNER_DECISIONS.md    # Owner decisions #1-#8
│   ├── brd/                  # Business Requirements + Official_text/
│   └── adr/                  # Architecture Decision Records (0001..0009)
├── AGENTS.md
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

## Docs Map

- [docs/BASELINE.md](docs/BASELINE.md) — Current repository baseline (`2026-12-07`), branch/tag inventory, corpus status
- [docs/adr/INDEX.md](docs/adr/INDEX.md) — Architecture Decision Records (`ADR-0001..0009`)
- [docs/architecture/STRUCTURE.md](docs/architecture/STRUCTURE.md) & [POC-PLAN.md](docs/architecture/POC-PLAN.md) — Target workspace, 13-module BRD mapping, `POC-00..19`
- [docs/specs/README.md](docs/specs/README.md) — Spec framework, [BACKLOG.md](docs/specs/BACKLOG.md), [BRD-READINESS.md](docs/specs/BRD-READINESS.md), [TRACEABILITY.csv](docs/specs/TRACEABILITY.csv), [SPEC-GL-001.md](docs/specs/SPEC-GL-001.md)
- [docs/OWNER_DECISIONS.md](docs/OWNER_DECISIONS.md) — Open owner decisions `#1–#8`
- [docs/ROADMAP.md](docs/ROADMAP.md) — Backward-scheduled phases (`P0–P9`) & spec gates to `01/07/2027`

## Key References

- [AGENTS.md](AGENTS.md) — Source of truth for architecture boundaries and financial safety rules
- [docs/ROADMAP.md](docs/ROADMAP.md) — Dependency-ordered implementation roadmap from BRD
- [DEVELOPER_GUIDELINES.md](DEVELOPER_GUIDELINES.md) — Rust style, VAS docstring template, and PR checklist
- [docs/brd/STATUS.md](docs/brd/STATUS.md) — BRD module status and [16-audit-report.md](docs/brd/16-audit-report.md)
