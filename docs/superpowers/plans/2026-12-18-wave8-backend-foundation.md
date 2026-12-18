# Wave 8 Plan: Backend Foundation Verification & Hardening

**Goal:** Verify the existing Rust + Actix Web + SQLx + PostgreSQL Unified Modular Monolith backend foundation (`src/firm/`, `src/accounting_core/context.rs`, `src/ops/`, `migrations/`) meets all Wave 8 criteria.

## Tasks

1. **Verify Unified Modular Monolith & Boundaries**
   - Confirm `src/firm/`, `src/accounting_core/`, `src/ops/` compile cleanly with `cargo fmt --all --check` and `cargo clippy --all-targets -- -D warnings`.
2. **Verify Firm Control DB, Migrations & Client DB Resolver**
   - Run `cargo test` (including `tests/postgres_smoke.rs`) against live PostgreSQL 16.14 (`accounting_control`).
   - Verify `ActiveClient::resolve` enforces `status == "ACTIVE"` and isolates client DB pools.
3. **Verify Auth, Session & Auditability**
   - Confirm Argon2id password hashing, HTTP-only session cookie, `GET /api/v1/auth/me` server-derived identity, and `tracing` structured logging.
4. **Deliverable**
   - Output verified test & clippy results.
