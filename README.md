# money-flow

Audit-grade, on-premise double-entry accounting and practice-management engine written in Rust (2024 edition), designed for Vietnamese accounting service firms under **Thông tư 99/2025/TT-BTC**, **Thông tư 133/2016/TT-BTC**, and **Luật Kế toán 88/2015/QH13** (Go-live target: `01/07/2027`).

> **Project Stage:** Clean restart from the verified BRD (`docs/brd/`). Legacy prototype code from `bd7c642` is archived under git tag `legacy/backend-bd7c642`.

## Target Architecture (Hybrid Modular Monolith — [ADR-0009](docs/adr/0009-hybrid-architecture.md), [ADR-0010](docs/adr/0010-workspace-layering-and-crate-boundaries.md))

```text
[React + TS + AntD + TanStack Query (PWA default / Tauri 2 if Decision #7)]
        │  Mode A (Online HTTPS)              │  Mode B (Offline Encrypted Drafts)
        ▼                                     ▼  (Command Outbox -> Inbox Sync)
apps/server ──► crates/api ──► crates/app ──► crates/domain (Pure, Zero I/O)
                                    │
                                    ▼
                        crates/store-sqlite & crates/sync
                        ├── registry.db      (users, clients, sessions, sync devices)
                        └── clients/{id}.db  (1 SQLite WAL DB per client + company_id)
```

1. **Pure Core (`crates/domain`, `crates/app`):** Entities, invariants (`rust_decimal::Decimal`), use-cases, and port traits (`Clock`, `Sequencer`, `AuditSink`); zero I/O or clock access.
2. **Adapters (`crates/store-sqlite`, `crates/sync`, `crates/api`):** `rusqlite` single-writer actors (`BEGIN IMMEDIATE`, `synchronous=FULL`, `foreign_keys=ON`), embedded checksummed `/migrations`, Axum 0.8 REST API, and command sync.
3. **Binaries (`apps/server`, `apps/tools`):** Composition root and CLI maintenance utilities.

> **Deployment Note:** On-premise local server (`DATA_DIR` on local disk; **never** place SQLite files on a network share). E-invoice and bank/tax integrations operate online-only.

## Directory Structure

```text
money-flow/
├── Cargo.toml                # Virtual workspace (resolver = "3", edition 2024)
├── rust-toolchain.toml       # Pinned Rust stable toolchain
├── deny.toml                 # Layering ban rules for domain & app
├── crates/                   # domain, app, store-sqlite, sync, api, testkit
├── apps/                     # server, tools
├── migrations/               # registry/, client/ (embedded & checksummed SQL)
├── tests/                    # accounting/, isolation/, sync/, crash/
├── poc/                      # POC-00..19 harnesses (see poc/README.md)
├── rust-skills/              # Reusable 26-skill Rust library (see rust-skills/README.md)
├── docs/
│   ├── README.md             # Master documentation index
│   ├── BASELINE.md           # Current baseline & branch/tag inventory
│   ├── ROADMAP.md            # P0-P9 schedule & spec gates to 01/07/2027
│   ├── OWNER_DECISIONS.md    # Owner decisions #1-#8
│   ├── specs/                # TEMPLATE.md, BACKLOG.md, BRD-READINESS.md, TRACEABILITY.csv
│   ├── brd/                  # Business Requirements + Official_text/
│   └── adr/                  # ADR-0001..0010 (see docs/adr/INDEX.md)
├── AGENTS.md                 # Single source of truth for AI coding agents
├── GEMINI.md                 # Workspace operational & caveman-mode rules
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
