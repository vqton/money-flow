# AGENTS.md: Developer Guide & Invariants for AI Coding Agents

## 1. Project One-Liner & Prime Directive
`money-flow` is an audit-grade double-entry accounting engine written in Rust (2024 edition) compliant with Vietnamese statutory accounting standards (Circular 99/2025/TT-BTC, Circular 91/2026/TT-BTC, Law 88/2015/QH13).  
**Prime Directive**: Monetary amounts must strictly be `rust_decimal::Decimal` (never float); closed accounting periods are immutable; posted records are never physically deleted.

## 2. Verified Commands & Build Performance Rules
Run all cargo commands against the root `Cargo.toml`:
```powershell
# Fast inner-loop during active edits (targeted crate only)
cargo check -p domain -p app
cargo test -p domain -p app

# Final verification gate (run once at task completion, never concurrently)
cargo fmt --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Production optimized binary build
cargo build --release --workspace

# Run server binary on 127.0.0.1:3000
cargo run -p server
```

**Build Performance Rules (8 GB RAM / 4-Core Windows):**
* **Never run concurrent Cargo builds:** Execute `cargo` commands sequentially in one shell call so `target/` lock contention never occurs.
* **Target first, workspace last:** During iterative edits, run `cargo check -p <crate>` and `cargo test -p <crate>`; reserve `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` for the final completion gate.
* **Avoid redundant passes:** Do not run `cargo check` right before `cargo clippy` (`clippy` already runs full type-checking), and never run `cargo clean` routinely.

## 3. Target Architecture Boundaries
> **Note:** This describes the **target hybrid workspace** ([ADR-0009](docs/adr/0009-hybrid-architecture.md), [ADR-0010](docs/adr/0010-workspace-layering-and-crate-boundaries.md), [STRUCTURE.md](docs/architecture/STRUCTURE.md)); domain modules are not implemented yet (clean restart from `docs/brd/`).

Layered Cargo workspace (`crates/*`, `apps/*`, `migrations/{registry,client}`, `tests/*`):
* **Domain Crate (`crates/domain`):** Pure entities, value objects (`Money`), and double-entry / invariant checks (`rust_decimal::Decimal`). **Must NEVER import** `axum`, `rusqlite`, `tokio`, `sqlx`, or any clock/I/O crate; receives time and voucher numbers via parameters/ports. BRD modules live as subfolders inside `domain/` and `app/`.
* **Application Crate (`crates/app`):** Use-cases and port traits (`Clock`, `Sequencer`, `AuditSink`); depends only on `domain`.
* **Persistence Crate (`crates/store-sqlite`):** `rusqlite` DB-per-client (`{CLIENT_DB_DIR}/{company_id}.db`) + `registry.db` managed by a single writer actor per client DB (`BEGIN IMMEDIATE`), separate readers, WAL, `synchronous=FULL`, `foreign_keys=ON`, Online Backup API / `VACUUM INTO`, embedded checksummed `/migrations`, and atomic `audit_logs`.
* **Sync Crate (`crates/sync`):** Command-based Outbox/Inbox, UUID idempotency, conflict detection, and `restore_epoch` (`P8`).
* **Interface Crate (`crates/api`):** Axum 0.8 routing, payload validation, `ApiError` status mapping, and server-side session extractors ([ADR-0003](docs/adr/0003-server-derived-identity.md)).
* **Binaries & Dev (`apps/server`, `apps/tools`, `crates/testkit`):** Composition root (`config -> store -> app -> api`), CLI maintenance tools, and dev-only test harnesses.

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
7. **Single Writer & `BEGIN IMMEDIATE`:** Only one writer thread/actor may write to a given client DB; all write transactions must use `BEGIN IMMEDIATE`. Never execute `VACUUM INTO` or `PRAGMA wal_checkpoint(TRUNCATE)` inside an active `BEGIN IMMEDIATE` transaction — run them on a dedicated non-transactional connection.
8. **Server-Assigned Time & Gapless Voucher Numbers:** Audit timestamps and official voucher sequence numbers are assigned exclusively by the server inside the posting transaction; device clocks are never trusted.
9. **No DB File Sync & No Network Shares:** Offline sync uses idempotent command Outbox/Inbox (UUID-keyed), never SQLite file sync or last-write-wins. Placing SQLite DBs on network shares (SMB/NFS) is strictly prohibited.

## 5. Security Rules
* **Parameterized SQL Only**: Every SQL statement must use parameterized binding (`rusqlite::params![...]`). Never use string interpolation or `format!` for SQL.
* **Secrets Management**: No API keys, passwords, or credentials in code, tests, or documentation.
* **Explicit Auth Design Constraint:** Per [ADR-0003](docs/adr/0003-server-derived-identity.md) and [ADR-0005](docs/adr/0009-hybrid-architecture.md), `created_by`/`actor` must be server-derived from verified server-side sessions in `registry.db` (Argon2id + session token), never client-supplied. Never add public endpoints without documenting an explicit auth requirement.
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

## 8. Change Protocol (Principle → Skill: `THINK → DO → CHECK → DISTILL`)
Follow [karpathy-guidelines](.agents/skills/karpathy-guidelines/SKILL.md) and route principles to matching skills in `.agents/skills/` (`rust-*`, `caveman-commit`, etc.) using **`THINK → DO → CHECK → DISTILL`**:
1. **THINK (Think Before Coding):** When `.codegraph/` exists, query CodeGraph (`codegraph_explore` / `codegraph explore`) before grep or reading files; surface assumptions and ambiguities before editing; load matching skills; state a minimal plan and simpler alternatives if warranted. For new statutory rules, DB migrations, or multi-module backend features, write/update the feature specification (`specs/`) before planning; for UI wiring or isolated fixes on existing APIs, a lightweight task plan + TDD suffices.
2. **DO (Simplicity & Surgical Changes):** Write the minimum code that solves the problem; touch only what the task requires; no speculative abstractions or unrequested refactors.
3. **CHECK (Goal-Driven Execution):** Define verifiable success criteria, run targeted checks (`cargo check -p <crate>`, `cargo test -p <crate>`) first, then the final sequential gate (`cargo fmt --check`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`).
4. **DISTILL:** Report only directly observed outputs/paths, update specs/docs when contracts change, and capture reusable lessons via `/learn`.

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
