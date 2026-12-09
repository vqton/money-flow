# Test Performance Diagnosis — `money-flow`

**Date:** `2026-12-09`  
**Toolchain / Host:** Rust `2024` edition, Windows, `.cargo/config.toml` (`[build] jobs = 2` for 8 GB RAM / 4-core Windows).  
**Scope:** Read-only diagnosis (`cargo test --workspace` feedback loop). No source code or Cargo configuration was modified.

---

## 1. Actual Workspace Structure
From root `Cargo.toml` (`resolver = "3"`):
- **`members` (`9` crates):** `crates/domain`, `crates/app`, `crates/store-sqlite`, `crates/sync`, `crates/api`, `crates/testkit`, `apps/server`, `apps/tools`, `poc`.
- **`default-members`:** `crates/*`, `apps/*` (`poc` is excluded from default members, but **included** in `--workspace`).
- **Build scripts (`build.rs`):** None in any workspace crate.
- **Dev profile (`Cargo.toml`):** `[profile.dev]` sets `debug = "line-tables-only"`, `incremental = true`, and `[profile.dev.package."*"] debug = false`.
- **Cargo config (`.cargo/config.toml`):** `[build] jobs = 2`.

## 2. Actual Test Architecture
- **Total workspace tests:** `157` passing tests across unit tests, integration tests (`tests/*.rs`), and `poc` suites.
- **Ignored tests:** `0` (`#[ignore]` not used).
- **Integration test files (`tests/*.rs`):**
  - `crates/domain/tests/`: `7` files (`auth_rbac`, `cash_compliance`, `cash_reconcile`, `gl_period_account`, `gl_trial_balance`, `gl_voucher`, `smoke`) — pure in-memory domain tests, **no SQLite**.
  - `crates/app/tests/`: `5` files + `support/mod.rs` — use-case orchestration tests.
  - `crates/store-sqlite/tests/`: `12` files (`audit_logs`, `auth_registry`, `backup_restore`, `cash_adversarial`, `cash_uow`, `client_pool`, `gl_trial_balance`, `gl_uow`, `smoke`, `sync_adversarial`, `sync_outbox_inbox`, `writer_group_commit`) — real SQLite integration tests.
  - `crates/sync/tests/`: `2` files (`outbox_inbox`, `restore_epoch`).
  - `crates/api/tests/`: `6` files (`auth_routes`, `cash_routes`, `document_routes`, `gl_routes`, `gl_trial_balance_route`, `smoke`).
  - `crates/testkit/tests/`: `1` file (`layering.rs` — enforces `domain` has no `axum`/`rusqlite`/`tokio`/`sqlx`).
  - `apps/server/tests/`: `2` files (`http_adversarial`, `http_smoke`).
  - `apps/tools/tests/`: `1` file (`cli_ops`).
  - `poc/tests/`: `4` files (`lru_actor_poc`, `remaining_pocs`, `sqlite_core_pocs`, `sync_isolation_pocs`).

## 3. SQLx and SQLite Configuration
- **SQLx:** **Not used.** `Cargo.toml` and `Cargo.lock` have `0` `sqlx` dependencies (`#[sqlx::test]` and `SQLX_OFFLINE` do not apply). `docs/adr/0009-hybrid-architecture.md` and `docs/architecture/POC-PLAN.md` (`POC-00`) explicitly selected `rusqlite` over SQLx.
- **SQLite (`rusqlite = "0.43"`, `features = ["bundled", "backup"]`):**
  - Configured in `crates/store-sqlite/src/connection.rs`: `PRAGMA journal_mode = WAL`, `PRAGMA synchronous = FULL`, `PRAGMA foreign_keys = ON`, `busy_timeout = 5000 ms`.
  - Write serialization via `WriterActor` (`BEGIN IMMEDIATE` + group commit) and warmed read-only connections via `open_reader`.
  - Tests use isolated per-test `tempfile::tempdir()` file-based SQLite databases (no shared mutable DBs, no `:memory:` multi-connection pitfalls).

## 4. CI/CD Configuration
- No `.github/workflows/` directory exists in the repository.
- Verification is local/manual per `AGENTS.md`: `cargo fmt --check`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, plus `deny.toml` (`cargo deny check bans`).

## 5. Baseline Measurements (Measured)

| Command / Scenario | Measured Time | Exit |
|---|---:|---:|
| `cargo check --workspace` (cold `CARGO_TARGET_DIR`) | **91.3s** | 0 |
| `cargo test --workspace --no-run --timings` (cold `CARGO_TARGET_DIR`) | **154.0s** | 0 |
| `cargo check --workspace` (warm) | **4.2s** | 0 |
| `cargo test --workspace --no-run --timings` (warm) | **1.2s** | 0 |
| `cargo test --workspace` (warm, all `157` tests) | **41.7s** | 0 |
| `cargo test -p domain` (warm) | **4.5s** | 0 |
| `cargo test -p store-sqlite --test cash_uow` (warm) | **5.9s** | 0 |
| `cargo test -p app --test cash_vouchers` (warm) | **1.6s** | 0 |
| Incremental: touch `crates/domain/src/lib.rs` → `cargo test --workspace --no-run` | **32.8s** | 0 |
| Incremental: touch `crates/domain/src/lib.rs` → `cargo test --workspace` | **41.4s** | 0 |
| Incremental: touch `crates/domain/src/lib.rs` → `cargo test -p domain` (focused) | **4.8s** | 0 |
| Incremental: touch `crates/store-sqlite/src/writer.rs` → `cargo test -p store-sqlite` | **22.3s** | 0 |
| Incremental: touch `apps/server/src/lib.rs` → `cargo test --workspace --no-run` | **33.2s** | 0 |

## 6. Slowest Compilation Targets (`cold_test_norun_timings`)
From `cargo test --workspace --no-run --timings` (`154.0s` total, `jobs = 2`):
1. `windows-sys`: **12.56s**
2. `syn` (2 builds): **10.55s**, **8.78s**
3. `api`: **9.76s**
4. `tokio`: **8.13s**
5. `axum`: **7.92s**
6. `store-sqlite`: **7.36s**
7. `server` (bin): **6.65s**
8. `regex-automata`: **6.23s**
9. `serde_derive`: **6.17s**
10. `server` (lib): **5.91s**

## 7. Slowest Test Binaries (`warm_test_workspace`)
From `cargo test --workspace` (`41.7s` total, `157` tests):
1. `poc` — `tests\lru_actor_poc.rs` (`1` test): **7.82s**
2. `poc` — `tests\sqlite_core_pocs.rs` (`5` tests): **4.66s**
3. `poc` — `tests\remaining_pocs.rs` (`6` tests): **3.37s**
4. `poc` — `tests\sync_isolation_pocs.rs` (`7` tests): **2.87s**
5. `store-sqlite` — `tests\writer_group_commit.rs` (`3` tests): **0.36s**
6. `testkit` — `tests\layering.rs` (`1` test): **0.36s**
7. `store-sqlite` — `tests\cash_uow.rs` (`4` tests): **0.29s**
8. `store-sqlite` — `tests\cash_adversarial.rs` (`4` tests): **0.27s**
9. `store-sqlite` — `tests\sync_adversarial.rs` (`4` tests): **0.27s**
10. `server` — `tests\http_adversarial.rs` (`1` test): **0.26s**

All `domain`, `app`, `api`, `sync`, `store-sqlite`, `server`, and `tools` test binaries execute in **≤ 0.36s** each.

## 8. Database Setup Costs & Identified Bottlenecks (Facts vs Hypotheses)
1. **Measured Fact — `poc` dominates test execution:** `4` `poc` test binaries account for **18.72s** of execution time alone (nearly half of the `41.7s` warm `cargo test --workspace` run), whereas all product unit/integration test binaries (`domain`, `app`, `store-sqlite`, `api`, `sync`, `server`, `tools`) execute in **< 0.4s** each.
2. **Measured Fact — `--workspace` recompilation fan-out on edits:** Touching `domain/src/lib.rs` and running `cargo test -p domain` takes **4.8s**, whereas `cargo test --workspace --no-run` takes **32.8s** (`6.8×` slower) because it recompiles/relinks downstream crates (`app`, `store-sqlite`, `sync`, `api`, `server`, `tools`, `poc`) and all `40+` test binaries.
3. **Measured Fact — `jobs = 2` caps cold/incremental build parallelism:** `.cargo/config.toml` sets `jobs = 2` to protect 8 GB RAM, making cold `cargo test --workspace --no-run` take **154.0s** and `store-sqlite` (`12` separate integration test binaries) take **22.3s** when `writer.rs` is touched.
4. **Hypothesis (unmeasured per-binary link split):** Much of `incr_store_touch_focused_store` (**22.3s**) is likely linking `12` separate `tests/*.rs` binaries against `rusqlite` + `store-sqlite` rather than test execution (`~2.0s` total execution).

## 9. Recommended Optimization Priorities
1. **Inner-loop scope (`cargo test` without `--workspace`, or `-p <crate>`):** `Cargo.toml` already defines `default-members = ["crates/*", "apps/*"]` excluding `poc`. Running `cargo test -p <changed-crate>` during active edits cuts feedback from **41.4s** to **1.6s–5.9s** (`domain`: **4.8s**, `app --test cash_vouchers`: **1.6s**), reserving `cargo test --workspace` for pre-merge gates.
2. **Consolidate `store-sqlite/tests/*.rs` binaries (optional, if `store-sqlite` link time hurts):** Grouping related `store-sqlite` integration tests into fewer test binaries reduces per-binary link overhead on `writer.rs` / `store-sqlite` edits.
3. **Keep `poc` out of everyday inner-loop runs:** `poc` is already excluded from `default-members`; running `cargo test` (default members) skips the **18.72s** `poc` stress suite while keeping all product tests green.
4. **Keep `cargo test --workspace` as the final PR/merge gate** per `AGENTS.md`.
