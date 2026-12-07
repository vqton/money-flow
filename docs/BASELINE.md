# Repository Baseline (`money-flow`) — State as of `2026-12-07`

> **Purpose:** Single source of truth for the current repository state, superseding the `2026-12-07` discovery snapshots in `docs/discovery/`.

---

## 1. Git Branches, Tags & Working Tree

- **Active Branch for Spec Baseline:** `docs/spec-baseline` (branched from `docs/architecture-hybrid` at `80957d2`; `chore/resolve-conflicts` at `0825212` is already an ancestor — linear history preserved, `main` untouched).
- **Working Tree Status:** Clean prior to `docs/spec-baseline` commits.
- **Proposal Input Note:** `source proposal not in repo; copy manually` (`docs/architecture/PROPOSAL-hybrid-sqlite.md` was not present in repo or attached; [ADR-0009](adr/0009-hybrid-architecture.md) captures all approved architectural decisions).

| Ref Type | Name | Commit | Summary |
|---|---|---|---|
| **Branch** | `docs/spec-baseline` | *(HEAD)* | BRD readiness, spec framework, `SPEC-GL-001` |
| **Branch** | `docs/architecture-hybrid` | `80957d2` | Hybrid ADR-0009, `STRUCTURE.md`, `POC-PLAN.md`, `ROADMAP.md`, `.agents/skills`, CodeGraph MCP |
| **Branch** | `chore/resolve-conflicts` | `0825212` | Clean restart + F1 legal texts + F2 ADRs `0005..0008` |
| **Branch** | `main` | `b512a04` | Merged `0825212` + `P0-07` prototype commit (untouched per baseline policy) |
| **Branch** | `backup/pre-resolve-2026-12-07` | `bd7c642` | Pre-resolve safety backup |
| **Branch** | `p0-4/period-guard` | `f0cb07b` | Legacy branch |
| **Branch** | `p0/implementation` | `57df54d` | Legacy branch |
| **Branch** | `test/tiered-strategy` | `63d67a3` | Legacy branch |
| **Tag** | `legacy/backend-bd7c642` | `bd7c642` | Archived legacy `backend/` prototype |
| **Tag** | `wip-20261207-storage-wiring` | `c39fcc8` | Legacy WIP storage wiring snapshot |

---

## 2. Current Reality Summary

- **Target Architecture ([ADR-0009](adr/0009-hybrid-architecture.md) & [STRUCTURE.md](architecture/STRUCTURE.md)):**
  - **Backend:** Rust (2024 edition) + Axum 0.8 + Tokio modular monolith; `rusqlite` DB-per-client (`{company_id}.db`) + `registry.db`; single writer actor per client DB (`BEGIN IMMEDIATE`), separate readers, WAL, `synchronous=FULL`, `foreign_keys=ON`, Online Backup API / `VACUUM INTO`, Argon2id + server-side sessions ([ADR-0003](adr/0003-server-derived-identity.md)), idempotent command Outbox/Inbox sync.
  - **Frontend:** React + TypeScript + Ant Design + TanStack Query (PWA default; Tauri 2 optional per Owner Decision `#7`).
  - **Implementation State on `docs/spec-baseline`:** Clean-restart Cargo placeholder (`src/` skeleton only; **no domain modules implemented yet**; no module code may start until its `SPEC-*` is `Approved`).
- **BRD & Module Scope (`13` BRD Modules):**
  - `GL`, `CASH`, `AP`, `AR`, `INV`, `FA`, `PAY`, `TAX`, `COST`, `CLOSE`, `PRACTICE`, `NFR`, `MIG` — mapped 1-to-1 to target crates in [STRUCTURE.md](architecture/STRUCTURE.md).
- **Legal Corpus (`docs/brd/Official_text/`):**
  - **68 files** total ([INDEX.md](brd/Official_text/INDEX.md)): 47 usable official texts (`TEXT_OK` PDFs + `phapluat.gov.vn` HTML extracts), 14 signed official scan PDFs (`SCAN_NO_TEXT` / `NO_TEXT`), 1 local WinRT OCR reference (`NQ-353-NQ-CP_06112026_OCR.txt`), 6 excluded secondary/draft files in `_secondary-notes-and-drafts/`.
  - Unattached downloadable base texts (`NOT FOUND` in F1): `TT 48/2019/TT-BTC` base text (mitigated by `TT 24/2022` + `QĐ 1760/QĐ-BTC`) and `Luật BHYT 25/2008/QH12` base text (mitigated by `46/2014` + `51/2024`).
- **Open Items & Owner Decisions:**
  - Legal/BRD open items tracked in [open-items.md](brd/open-items.md) and [BRD-READINESS.md](specs/BRD-READINESS.md).
  - Owner Decisions `#1–#8` tracked in [OWNER_DECISIONS.md](OWNER_DECISIONS.md) (all 8 pending owner's own commit/confirmation).
