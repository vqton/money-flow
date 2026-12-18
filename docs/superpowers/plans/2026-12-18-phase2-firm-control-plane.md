# Phase 2 — Firm Control Plane Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement the Firm Control Plane in `accounting`: provider authentication (Argon2id + HTTP-only session cookies), client company registry, server-side trusted database resolver, and operational audit logging on MariaDB.

**Architecture:** Unified Modular Monolith (`src/firm/`). All Firm Control Plane state lives in `accounting_control` (MariaDB) via `sqlx::MySqlPool`. Actix Web handlers delegate to `firm` use-cases; frontend never supplies DB names or connection strings.

**Tech Stack:** Rust 2024, Actix Web 4, SQLx 0.8 (`mysql`), `argon2`, `rand`, `chrono`, `uuid`.

## Global Constraints

- Zero `unwrap()`/`expect()` in non-test code.
- Parameterized SQLx queries only (no string interpolation).
- `///` doc comments on all public structs, enums, errors, and functions.
- Run `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings` sequentially.

## Review Focus

- Empty or malformed MST (`company_id`) rejected with `422 Unprocessable Entity`.
- Invalid credentials or expired/missing session cookie rejected with `401 Unauthorized`.
- Switching to a non-existent or `SUSPENDED` client rejected with `404`/`422`, never leaking another client's data.
- Password hashes (`password_hash`) never serialized in any API response.
- Operational audit log entry written for login, client registration, and client switch.

---

### Task 1: Control DB Pool, Migrations & Session Table

**Files:**
- Modify: `Cargo.toml` (add `argon2 = "0.5"`, `rand = "0.8"`)
- Create: `migrations/control/0002_sessions.sql`
- Create: `src/firm/db.rs`
- Modify: `src/firm/mod.rs`, `src/main.rs`

- [ ] **Step 1:** Add `argon2` and `rand` to `Cargo.toml`.
- [ ] **Step 2:** Create `migrations/control/0002_sessions.sql` with `provider_sessions (token VARCHAR(64) PRIMARY KEY, user_id BIGINT NOT NULL, active_company_id VARCHAR(20) NULL, expires_at TIMESTAMP NOT NULL, created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP)`.
- [ ] **Step 3:** Implement `src/firm/db.rs` with `connect_control_pool(&AppConfig)` and `run_control_migrations(&MySqlPool)`.
- [ ] **Step 4:** Run `cargo check` and `cargo test`.

---

### Task 2: Provider Authentication & Session Extractor

**Files:**
- Create: `src/firm/auth.rs`
- Modify: `src/firm/mod.rs`, `src/lib.rs`

- [ ] **Step 1:** Write unit tests for Argon2id password hashing/verification and session token generation.
- [ ] **Step 2:** Implement `POST /api/v1/auth/login`, `POST /api/v1/auth/logout`, and `GET /api/v1/auth/me` (returns `user_id`, `username`, `full_name`, `active_company_id`).
- [ ] **Step 3:** Implement `AuthenticatedUser` Actix Web `FromRequest` extractor reading HTTP-only session cookie `accounting_session`.
- [ ] **Step 4:** Run `cargo test` and `cargo clippy --all-targets -- -D warnings`.

---

### Task 3: Client Registry, Trusted DB Resolver & Operational Audit

**Files:**
- Create: `src/firm/registry.rs`
- Modify: `src/firm/mod.rs`, `src/lib.rs`

- [ ] **Step 1:** Write unit tests for MST validation (`10` or `13` digits) and `database_name` derivation (`accounting_client_<mst>`).
- [ ] **Step 2:** Implement `POST /api/v1/firm/clients` (register client + insert `operational_audit_logs`), `GET /api/v1/firm/clients`, and `POST /api/v1/firm/clients/{company_id}/switch` (updates `active_company_id` on session + logs audit).
- [ ] **Step 3:** Implement `resolve_client_db_name(pool, company_id)` in `src/firm/registry.rs` (rejects `SUSPENDED` or missing clients).
- [ ] **Step 4:** Run `cargo fmt --check`, `cargo test`, and `cargo clippy --all-targets -- -D warnings`.
