# AGENTS.md: Developer Guide & Invariants for AI Coding Agents

## 1. Project One-Liner & Prime Directive
`money-flow` is an audit-grade double-entry accounting engine written in Rust (2024 edition) compliant with Vietnamese statutory accounting standards (Circular 99/2025/TT-BTC, Circular 91/2026/TT-BTC, Law 88/2015/QH13).  
**Prime Directive**: Monetary amounts must strictly be `rust_decimal::Decimal` (never float); closed accounting periods are immutable; posted records are never physically deleted.

## 2. Verified Commands
Run all cargo commands against the root `Cargo.toml`:
```powershell
# Run all tests
cargo test

# Unit tests only
cargo test --lib

# API HTTP integration tests only
cargo test --test api_tests

# Property-based fuzzing tests only
cargo test --test property_tests

# Clippy linter with zero warnings tolerance
cargo clippy --all-targets -- -D warnings

# Code formatting check
cargo fmt --check

# Production optimized binary build
cargo build --release

# Run daemon on 127.0.0.1:3000
cargo run
```

## 3. Target Architecture Boundaries
> **Note:** This describes the **target hybrid architecture** ([ADR-0005](docs/adr/0005-hybrid-architecture.md) & [STRUCTURE.md](docs/architecture/STRUCTURE.md)); domain modules are not implemented yet (clean restart from `docs/brd/`).

Target 5-layer clean architecture across the Cargo workspace (`apps/server`, `crates/shared`, `crates/infrastructure/*`, `crates/modules/*`, `migrations/{registry,client}`, `tests/*`):
* **Domain Layer (`crates/shared` & `crates/modules/*/domain`):** Pure entities and double-entry / invariant checks (`rust_decimal::Decimal`). **Must NEVER import** `axum`, `rusqlite`, or any I/O crate.
* **Application Layer (`crates/modules/*/application`):** Use-cases, port traits, and statutory workflows (e.g. 4-step closing engine over `BTreeMap` balance maps); no direct database connection handles.
* **Persistence Layer (`crates/infrastructure/database`, `backup`, `synchronization`):** `rusqlite` DB-per-client (`{CLIENT_DB_DIR}/{company_id}.db`) + `registry.db` managed by a single writer actor per client DB (`BEGIN IMMEDIATE`), separate readers, WAL, `synchronous=FULL`, `foreign_keys=ON`, Online Backup API / `VACUUM INTO`, parameterized DDL/DML, and atomic `audit_logs`.
* **Interface & Auth Layer (`apps/server`, `crates/infrastructure/authentication`, `authorization`):** Axum 0.8 routing, payload validation, status mapping, and server-side Argon2id + session extractors in `registry.db` ([ADR-0003](docs/adr/0003-server-derived-identity.md)).
* **Cross-Cutting (`apps/server`, `crates/infrastructure/logging`):** 12-factor environment configuration (`HOST`, `PORT`, `DATA_DIR`, `REGISTRY_DB_PATH`, `CLIENT_DB_DIR`, `BACKUP_DIR`, `SESSION_TTL`, `ENCRYPTION_KEY_PATH`, `BUSY_TIMEOUT_MS`, `LOG_LEVEL`, `LOG_DIR`, `LOG_FORMAT`, `FISCAL_YEAR_START_MONTH`) and `tracing` observability.

### 3.1 SOLID Principles & Design Patterns
This project follows SOLID (Martin, *Agile Software Development* 2002; *Clean Architecture* 2017) and named enterprise patterns (Fowler, *PoEAA* 2002; Evans, *DDD* 2003). Every contributor — human or AI — must respect these boundaries:

**SOLID enforcement:**
* **Single Responsibility**: Each module has exactly one reason to change. A repository module owns CRUD for one aggregate; a handler orchestrates one use-case; a domain module validates one invariant set.
* **Open–Closed**: Extend behavior by adding new files or modules, not by editing existing ones. New report types, new account categories, and new CLI subcommands each get their own module.
* **Liskov Substitution**: Any trait implementation must honor the full contract of that trait. Never return `unimplemented!()` or silently skip a required behavior.
* **Interface Segregation**: Consumers depend only on the methods they use. When a struct exposes methods for multiple audiences (e.g. voucher CRUD + reporting + disaster recovery), split it into focused traits or modules.
* **Dependency Inversion**: Domain and application layers depend on abstractions, not on concrete persistence types. `closing.rs` receives balance maps (`BTreeMap`), not `LedgerRepository` directly.

**Named patterns in use:**

| Pattern | Module(s) | Boundary rule |
|---|---|---|
| Domain Model | `models.rs` | Pure data + `Display`/`FromStr`. No I/O, no business logic. |
| Specification / Validator | `ledger.rs` | Stateless invariant checks. No database, no HTTP. |
| Domain Service | `closing.rs` | Pure calculation from balance maps. No `Connection` handle. |
| Repository | `db/*.rs` & `database.rs` facade | One repository per aggregate (`voucher_repo`, `account_repo`, etc.). Owns SQL. No business rules. |
| Unit of Work | SQLite transactions in `db/*.rs` | All mutations in a single `BEGIN..COMMIT` block. |
| Data Transfer Object | `dto/requests.rs`, `dto/mod.rs` | Maps domain ↔ HTTP. Owns serialization attributes. |
| Anti-Corruption Layer | `dto/error.rs` (`ApiError`) | Translates `AccountingError` → HTTP status codes. |
| Application Service | `handlers/*.rs` | Orchestrates domain + repo. No SQL, no invariant logic. |
| Guard / Protection Proxy | `auth.rs` | Typed role extractors (`RequireAdmin`, `RequireController`). |
| Composition Root | `state.rs`, `main.rs` | Wires all dependencies. Only place that knows all concrete types. |
| 12-Factor Config | `config.rs` | Environment-driven. No hard-coded connection strings or secrets. |
| Observer | `diagnostics.rs` | Panic hook + tracing subscribers. |

*References: McConnell, Code Complete 2e §24; Fowler, PoEAA Ch. 9–16; Evans, DDD Ch. 5, 8–9, 14; Martin, Clean Architecture Ch. 7–11; Ousterhout, A Philosophy of Software Design Ch. 4–5.*

## 4. Financial Safety Rules (Non-Negotiable)
1. **Zero-Float Guarantee**: Use `rust_decimal::Decimal` for all amounts and account balances. Never use `f32` or `f64`. Store in SQLite columns as `TEXT`.
2. **Double-Entry Invariants (`src/ledger.rs`)**: Every voucher must have $\ge 2$ lines, amounts $\ge 0$, no dual debit/credit on a single line, no zero lines (`debit == 0 && credit == 0`), and strict zero-sum equilibrium: $\sum \text{Debits} == \sum \text{Credits} > 0$. Never bypass `validate_voucher()`.
3. **Non-Destructive Lifecycle**: Never physically `DELETE` vouchers or voucher lines. Voiding sets `status = 'VOIDED'`, records timestamp, actor, and reason.
4. **Audit Trail**: Every state mutation (`CREATE_VOUCHER`, `VOID_VOUCHER`, `PERIOD_CLOSE`, `PERIOD_REOPEN`, `BACKUP`) must execute an atomic insert into `audit_logs` inside the same database transaction.
5. **Period Lock Integrity**: Any attempt to post or void transactions within a closed period (`accounting_periods.is_closed == 1`) must fail with `422 Unprocessable Entity` (`PERIOD_CLOSED` / `CANNOT_VOID_IN_CLOSED_PERIOD`). Never weaken or bypass period lock checks.
6. **DB-per-Client & Defense-in-Depth (`ADR-0005`):** Each client company uses an isolated SQLite file, AND every business table retains a `company_id` column as a second isolation layer.
7. **Single Writer & `BEGIN IMMEDIATE`:** Only one writer thread/actor may write to a given client DB; all write transactions must use `BEGIN IMMEDIATE`.
8. **Server-Assigned Time & Gapless Voucher Numbers:** Audit timestamps and official voucher sequence numbers are assigned exclusively by the server inside the posting transaction; device clocks are never trusted.
9. **No DB File Sync & No Network Shares:** Offline sync uses idempotent command Outbox/Inbox (UUID-keyed), never SQLite file sync or last-write-wins. Placing SQLite DBs on network shares (SMB/NFS) is strictly prohibited.

## 5. Security Rules
* **Parameterized SQL Only**: Every SQL statement must use parameterized binding (`rusqlite::params![...]`). Never use string interpolation or `format!` for SQL.
* **Secrets Management**: No API keys, passwords, or credentials in code, tests, or documentation.
* **Explicit Auth Design Constraint:** Per [ADR-0003](docs/adr/0003-server-derived-identity.md) and [ADR-0005](docs/adr/0005-hybrid-architecture.md), `created_by`/`actor` must be server-derived from verified server-side sessions in `registry.db` (Argon2id + session token), never client-supplied. Never add public endpoints without documenting an explicit auth requirement.
* **Synthetic Test Data**: Fixtures and tests must use synthetic data only; never commit real customer, employee, or corporate accounting data.

## 6. Coding Conventions
* **Style & Naming**: Format with `rustfmt`. Use `snake_case` for functions/modules, `PascalCase` for structs/enums.
* **Documentation**: Provide `///` doc comments on all public structs, enums, errors, and public functions.
* **Error Handling**: Use `thiserror::Error` for domain errors (`AccountingError`). Map all HTTP responses to structured JSON `ApiError` (`dto.rs`).
* **Logging**: Use `tracing::info!`, `warn!`, `error!`. Do not use `println!` or `eprintln!` in `src/` (except test helpers).
* **No Unjustified Panics**: Prohibit `unwrap()` and `expect()` in non-test application code unless provably unreachable and accompanied by an explanatory comment.
* **Module Size Limits**: No single `.rs` source file should exceed **500 lines of production code** (excluding `#[cfg(test)]` blocks). When a module approaches this limit, decompose it into a directory module (`mod.rs` + focused submodules) in the same PR. Inline `#[cfg(test)]` blocks are exempt from the count but should follow their host module when it splits. *Rationale: McConnell, Code Complete 2e §24.2; El Emam et al. 2001 — file size is the strongest single predictor of fault-proneness.*

## 7. Testing Rules
* Every money calculation or invariant change requires a unit test in `--lib`.
* Complex arithmetic (closing transfers, balances, trial balance) requires property-based fuzzing in `tests/property_tests.rs`.
* Every new or modified HTTP route requires an integration test case in `tests/api_tests.rs`.
* Always execute the full test suite (`cargo test`) before declaring work complete.

## 8. Change Protocol (Karpathy Guidelines Principle)
Follow [karpathy-guidelines](.agents/skills/karpathy-guidelines/SKILL.md) as a core engineering principle:
1. **Think Before Coding:** Surface assumptions and ambiguities before editing; state a minimal plan and simpler alternatives if warranted.
2. **Simplicity First:** Write the minimum code that solves the problem; no speculative abstractions or unrequested features.
3. **Surgical Changes:** Touch only what the task requires. Do not refactor unrelated modules, formatting, or comments; clean up only your own unused imports/variables/files. Do not add external dependencies without explicit technical justification.
4. **Goal-Driven Execution:** Define verifiable success criteria (failing test -> passing test) and run `cargo test` + `cargo clippy --all-targets -- -D warnings` to verify no regressions.

## 9. Do-Not-Touch / Caution List
* **Schema & Migrations (`src/db/`):** Target SQLite schema initialization and SQL migrations live in `src/db/`.
* `_verify/`: Untracked scratch validation workspace. Do not import or touch.
* `target/`: Compiler output directory.
* `.env*`: Local configuration files (never commit).

## 10. Known Gaps & Open Owner Questions
Before implementing solutions for these areas, ask the project owner:
1. **Identity & Auth**: Attribution (`created_by`, `actor`) is client-supplied; should we add JWT/mTLS middleware to enforce server-derived identity?
2. **SQLite Immutability Triggers**: Immutability is currently enforced by app code; should we install `BEFORE UPDATE/DELETE` triggers on `audit_logs`?
3. **Statutory Terminology**: Circular 99 renames Balance Sheet to "Statement of Financial Position"; should we rename `/api/v1/reports/balance-sheet`?
4. **Multi-Tenancy**: The app is single-tenant; what tenant resolution strategy (subdomain, header `X-Company-Id`) is desired for database-per-client?
5. **Foreign Currency**: Should we support non-VND accounting currencies per TT99 Art. 4?

## 11. Environment Notes
* **Platform**: Windows 10, PowerShell shell.
* **Toolchain Paths**: Rust toolchain located at `D:\rust\cargo\bin\rustc.exe`, Cargo home at `D:\rust\cargo`, repo at `D:\money-flow`.
* **User Working Style**: The owner prefers direct, verified implementation over repetitive clarifying questions for routine tasks. Ask questions only for irreversible architecture changes or statutory financial-rule modifications.

## 12. Definition of Done
A task is DONE only when:
1. `cargo test` passes 100%.
2. `cargo clippy --all-targets -- -D warnings` completes with 0 warnings.
3. No unjustified `unwrap()`/`expect()` introduced.
4. Double-entry invariants remain uncompromised.
5. Documentation updated if public interfaces or configurations changed.
6. Summary clearly lists all modified files and verification outputs.
