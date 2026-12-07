# Application Context (`money-flow`)

**Discovery Date:** `2026-12-07`  
**Workspace:** `D:\money-flow`  
**Git HEAD:** `bd7c642` (*Merge branch 'p0-4/period-guard'*)

---

## 1. Executive Summary

`money-flow` is specified as an audit-grade, on-premise double-entry accounting and practice-management application for a Vietnamese accounting service firm managing **50–200 client companies** (`one client = one company`), supporting **Thông tư 99/2025/TT-BTC** and **Thông tư 133/2016/TT-BTC**, with an official Go-live target of **`01/07/2027`** (`VERIFIED`: `docs/brd/00-context.md:8-9`, `docs/brd/02-foundation.md:42`, `AGENTS.md:4`).

**Critical Repository State (`CONFLICT`):**
- **Active Working Tree (Disk):** Contains only a minimal Rust placeholder (`src/main.rs:1-3`, `println!("Hello, world!");`), root `Cargo.toml:1-11` (`rust_decimal`, `serde`, `uuid`), governance docs, and the complete BRD + official legal corpus (`docs/brd/`). Running `cargo test --manifest-path D:\money-flow\Cargo.toml` compiles with 2 unused-dependency warnings and executes **0 tests** (`VERIFIED`).
- **Git `HEAD` (`bd7c642`):** `git status --short` shows `backend/` (47 source/migration/config files, 9 test files), `docs/plan/` (7 files), and 5 root docs (`APP_CONTEXT.md`, `DEV_STATUS.md`, `DEV_STATUS.new.md`, `PREREQUISITES.md`, `PROJECT.md`) marked as **deleted (`D`) in the working tree** (uncommitted) (`VERIFIED`).

---

## 2. Application Overview

- **Application Name:** `money-flow` (`VERIFIED`: `Cargo.toml:2`, `README.md:1`).
- **Business Domain:** Vietnamese statutory double-entry accounting, tax compliance (VAT, CIT, PIT, FCT, SST, Transfer Pricing), e-invoicing, payroll/social insurance, and multi-client accounting-firm practice management (`VERIFIED`: `docs/brd/01-legal-matrix.md:11-30`).
- **Target Users & Roles (`VERIFIED`: `docs/brd/02-foundation.md:56-64`):**
  1. `Firm Owner / Director`
  2. `Chief Accountant` (Reviewer / Approver)
  3. `Client-facing Accountant` (~10 clients per staff)
  4. `Junior Data Entry` (Draft only)
  5. `Client Director / External Auditor` (Read-only / Approval)
  6. `System Admin` (On-premise infrastructure only; no ledger/payroll access)
- **Main Entry Point (Active Disk):** `src/main.rs:1-3` (`fn main()`).
- **Development Status:** **Not implemented** in active working tree (`0` domain modules on disk; `backend/` deleted in working tree).

---

## 3. Technology Stack

| Layer | Technology | Version / Status | Evidence |
|---|---|---|---|
| Language | Rust (Edition 2024) | `rustc 1.100.0` / `cargo 1.100.0` (`VERIFIED`) | `Cargo.toml:4`, `cargo --version` |
| Decimal Arithmetic | `rust_decimal` | `1.43.0` (`VERIFIED` in `Cargo.lock:312-313`, unused in `src/main.rs`) | `Cargo.toml:8`, `Cargo.lock:312-313` |
| Serialization | `serde` | `1.0.229` (`VERIFIED` in `Cargo.lock:335-336`) | `Cargo.toml:9` |
| Identifiers | `uuid` (`v4`) | `1.29.3` (`VERIFIED` in `Cargo.lock:442-443`, unused in `src/main.rs`) | `Cargo.toml:10` |
| Web / DB / Testing (Planned / `AGENTS.md`) | Axum 0.8, SQLite (`rusqlite`), `thiserror`, `tracing`, `proptest` | `CONFLICT` — specified in `AGENTS.md:29-42`, absent from active `Cargo.toml:7-10` (`backend/Cargo.toml` deleted in working tree) | `AGENTS.md:29-42`, `Cargo.toml:7-10` |
| Frontend | None present | `VERIFIED` — BRD specifies on-premise LAN app (`docs/brd/14-module-nfr.md:47-49`); no frontend files exist | Repo root listing |

---

## 4. Architecture Overview

- **Active Disk Architecture:** Single binary crate (`src/main.rs`) with no domain modules (`VERIFIED`).
- **Specified Target Architecture (`AGENTS.md:27-68`):** Layered Clean Architecture separating:
  1. Domain (`models.rs`, `ledger.rs` — zero I/O)
  2. Application (`closing.rs` — pure `BTreeMap` calculations)
  3. Persistence (`db/*.rs`, `database.rs` — SQLite repositories, parameterized SQL, atomic `audit_logs`)
  4. Interface (`dto/`, `handlers/`, `auth.rs` — Axum 0.8 + role extractors)
  5. Cross-cutting (`config.rs`, `diagnostics.rs`, `state.rs`)

---

## 5. Project Structure (`VERIFIED` on Disk)

```text
D:\money-flow\
├── Cargo.toml                  # Single placeholder package (rust_decimal, serde, uuid)
├── Cargo.lock                  # Lockfile (v4, 551 lines)
├── src/main.rs                 # Hello World placeholder
├── .env.example                # 12-factor env template (JWT_SECRET, PORT, DATABASE_PATH, etc.)
├── AGENTS.md / GEMINI.md       # AI agent rules & architectural invariants
├── CODE_QUALITY_STANDARD.md    # Maintainability, auditability, decimal safety rules
├── DEVELOPER_GUIDELINES.md     # Rust style, VAS docstring template, R5 checklist
├── TESTING_STRATEGY.md         # 70/25/5 pyramid, proptest, ACID concurrency testing
├── docs/
│   ├── decisions.md            # BRD ID scheme & audit handling decisions (D0-D4)
│   └── brd/                    # 00-context.md .. 17-citation-audit-final.md + Official_text/ (53 files)
└── 1/plan/                     # Untracked copy of 7 planning markdown files
```

---

## 6. Business Domain Overview

The BRD (`docs/brd/01-legal-matrix.md` – `15-module-mig.md`) defines 20 compliance rules (`BR-COMP-001`..`020`) backed by **42 verified official Vietnamese legal texts** in `docs/brd/Official_text/INDEX.md`:
- Accounting: `Luật 88/2015/QH13`, `NĐ 174/2016/NĐ-CP`, `TT 99/2025/TT-BTC`, `TT 133/2016/TT-BTC`, `TT 45/2013/TT-BTC`.
- Tax & E-Invoice: `Luật 108/2025/QH15`, `NĐ 254/2026/NĐ-CP`, `TT 91/2026/TT-BTC`, `Luật 48/2024/QH15`, `NĐ 181/2025/NĐ-CP`, `NĐ 144/2026/NĐ-CP`, `NQ 204/2025/QH15`, `Luật 67/2025/QH15`, `NĐ 320/2025/NĐ-CP`, `NĐ 141/2026/NĐ-CP`, `NQ 43/2026/QH16`, `Luật 109/2025/QH15`, `NĐ 255/2026/NĐ-CP`, `TT 103/2014/TT-BTC`, `Luật 66/2025/QH15`.
- Labor/SI, Data/Cyber, E-Signature & AML: `Bộ luật Lao động 45/2019/QH14`, `Luật 41/2024/QH15`, `Luật 74/2025/QH15`, `NĐ 374/2025/NĐ-CP`, `NĐ 293/2025/NĐ-CP`, `NĐ 337/2025/NĐ-CP`, `Luật 20/2023/QH15`, `Luật 91/2025/QH15`, `NĐ 356/2025/NĐ-CP`, `Luật 116/2025/QH15`, `Luật 14/2022/QH15`.

---

## 7. Functional Module Inventory (Summary)

All **13 business modules** defined in `docs/brd/03-module-gl.md` through `15-module-mig.md` (`GL`, `CASH`, `AP`, `AR`, `INV`, `FA`, `PAY`, `TAX`, `COST`, `CLOSE`, `PRACTICE`, `NFR`, `MIG`) are **Not implemented** in the active working tree (`VERIFIED`; see `MODULE_INVENTORY.md` for details).

---

## 8. Database & Entity Relationships

- **Active Disk:** No database schema, migrations, or SQLite files exist on disk (`VERIFIED`; `backend/src/db/` is marked `D` in `git status`).
- **Abandoned Draft (`AGENTS.md:107`):** `backend/migrations/20261119000000_init.sql` (marked do-not-touch; also deleted on disk).

---

## 9. API & Integration Inventory

- **Active Disk:** **0** HTTP endpoints or external integrations implemented (`VERIFIED`).
- **Planned Integrations (`docs/brd/04-module-cash.md`, `06-module-ar.md`, `10-module-tax.md`):** Bank statement Excel/CSV import, E-Invoice XML/API with idempotency key, HTKK/eTax XML export.

---

## 10. User Interface & User Journeys

- **Active Disk:** No UI code exists (`VERIFIED`). User journeys are documented via Mermaid swimlanes in `docs/brd/02-foundation.md` and per-module `docs/brd/03-module-gl.md`..`15-module-mig.md`.

---

## 11. Security & Permission Model

- **Active Disk:** No auth/RBAC code exists (`VERIFIED`).
- **Configuration Template (`.env.example:5`):** Defines `JWT_SECRET` placeholder (minimum 32 chars).
- **Documented Gap (`AGENTS.md:116`):** Historical `backend/` lacked server-derived identity/JWT middleware (`CONFLICT` with `.env.example:5`).

---

## 12. Testing & Quality Assessment

- **Active Disk:** `cargo test --manifest-path D:\money-flow\Cargo.toml` passes with **0 tests** and **2 unused-dependency warnings** (`VERIFIED`).
- **Governance Standards:** `TESTING_STRATEGY.md` mandates 70/25/5 pyramid, `proptest`, and 100% coverage for `LedgerEntry` and `Balance` (`DEVELOPER_GUIDELINES.md:34-37`).

---

## 13. Development Conventions

Defined in `AGENTS.md`, `CODE_QUALITY_STANDARD.md`, `DEVELOPER_GUIDELINES.md`, and `TESTING_STRATEGY.md` (see `docs/discovery/DEVELOPER_GUIDELINES.md`).

---

## 14–17. Technical Debt, Limitations, Questions & Status Summary

- **Primary Technical Debt / Anomaly:** Uncommitted deletion of `backend/`, `docs/plan/`, and 5 root docs in `git status --short` (`P0`).
- **Implementation Status Summary:** **0/13** BRD modules implemented on disk; BRD and legal baseline are **Complete (42/47+ official texts verified; Go-live `01/07/2027` locked)**.
