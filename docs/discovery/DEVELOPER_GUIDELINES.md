> **Superseded by [docs/BASELINE.md](../BASELINE.md) (state as of 2026-12-07).**

# Development Guidelines (`money-flow`)

**Discovery Date:** `2026-12-07`  
**Sources Consolidated:** `AGENTS.md`, `GEMINI.md`, `CODE_QUALITY_STANDARD.md`, `DEVELOPER_GUIDELINES.md`, `TESTING_STRATEGY.md`.

---

## 1. Coding Standards & Naming Conventions

- **Rust Edition & Formatting:** Rust 2024 edition (`Cargo.toml:4`); format with `cargo fmt` (`AGENTS.md:86`).
- **Linter:** `cargo clippy --all-targets -- -D warnings` (zero warnings tolerance, `AGENTS.md:19`, `DEVELOPER_GUIDELINES.md:30`).
- **Naming:** `snake_case` for modules/functions/variables; `PascalCase` for structs/enums/traits (`AGENTS.md:86`, `DEVELOPER_GUIDELINES.md:8`).
- **File Size Limit:** Max **500 lines** of production code per `.rs` file (excluding `#[cfg(test)]`); decompose into directory modules (`mod.rs` + submodules) when approaching limit (`AGENTS.md:92`).
- **No Unjustified Panics:** Prohibit `unwrap()` and `expect()` in non-test code (`AGENTS.md:91`).

---

## 2. Architecture & Financial Safety Rules

- **Layering:** Domain (`models.rs`, `ledger.rs`) must never import `axum`, `rusqlite`, or I/O crates; `closing.rs` operates on `BTreeMap` without DB handles (`AGENTS.md:29-30`).
- **Zero-Float Guarantee:** Strictly `rust_decimal::Decimal` in Rust and `TEXT` in SQLite; never `f32`/`f64` (`AGENTS.md:72`, `DEVELOPER_GUIDELINES.md:40`).
- **Double-Entry & Non-Destructive Rules:** Minimum 2 lines, `debit >= 0 && credit >= 0`, no dual debit/credit, no zero lines, `sum(Debits) == sum(Credits) > 0`; never physically `DELETE` posted vouchers (`AGENTS.md:73-75`).

---

## 3. Error Handling & Logging

- **Domain Errors:** Use `thiserror::Error` (`AccountingError`); map HTTP errors to structured JSON `ApiError` (`AGENTS.md:88-89`, `DEVELOPER_GUIDELINES.md:11`).
- **Logging:** Use `tracing::{info, warn, error}!`; no `println!`/`eprintln!` in non-test application code (`AGENTS.md:90`).

---

## 4. Database & API Conventions

- **SQL:** Parameterized `rusqlite::params![...]` only; wrap mutations + `audit_logs` in a single `BEGIN..COMMIT` transaction (`AGENTS.md:76, 80`).
- **API:** Explicit auth decision required before adding public endpoints (`AGENTS.md:82`); `422 Unprocessable Entity` for closed-period violations (`AGENTS.md:77`).

---

## 5. Testing & Documentation Requirements

- **Testing Pyramid (`TESTING_STRATEGY.md:9-11`):** 70% unit, 25% integration, 5% E2E; `proptest` required for financial arithmetic (`AGENTS.md:96`, `TESTING_STRATEGY.md:20-23`); 100% coverage target for `LedgerEntry` and `Balance` (`DEVELOPER_GUIDELINES.md:34, 37`).
- **Documentation:** `///` doc comments on all public items (`AGENTS.md:87`, `CODE_QUALITY_STANDARD.md:24`); business-critical functions use the `# VAS Rationale / Arguments / Returns / Panics/Errors` template (`DEVELOPER_GUIDELINES.md:14-27`).
- **Note on Resolved Governance (`2026-12-07`):** `docs/adr/` now exists (`0001`, `0002`, `0003`); `#[audit_trail]` was retired in favor of atomic `audit_logs` inserts in `BEGIN..COMMIT`; per-migration/per-module `README.md` is recommended for new modules only; `AGENTS.md` is the single source of truth.

---

## 6. Skills & Operational Guidelines

- Follow `AGENTS.md` as source of truth (`GEMINI.md:1`).
- Use `codegraph_explore` (`.codegraph/` present at repo root) before grep/file reads when exploring implemented symbols (`GEMINI.md:9`).
- Use `caveman` skill style for terse chat responses while keeping persisted docs in normal technical prose.
