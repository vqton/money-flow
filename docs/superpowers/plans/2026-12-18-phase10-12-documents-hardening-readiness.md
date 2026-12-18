# Phase 10–12 — Documents, Production Hardening & Readiness Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Complete **Phase 10 (Documents & Exports)**, **Phase 11 (Production Hardening: backup/health/diagnostics)**, and **Phase 12 (Production Readiness checklist)** for `accounting`.

**Architecture:** Unified Modular Monolith (`src/ops/mod.rs` + `migrations/client/0006_documents.sql`). Documents store metadata in MariaDB with `company_id` isolation; operational endpoints expose DB health, backup metadata/export, and readiness status.

**Tech Stack:** Rust 2024, Actix Web 4, SQLx 0.8 (`mysql`), `chrono`, `serde`.

## Global Constraints

- Zero `unwrap()`/`expect()` in non-test code.
- Parameterized SQLx queries only.
- `ActiveClient::resolve` for client-scoped operations; `AuthenticatedUser` for firm-level ops.
- Run `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, then `/requesting-code-review`, `README.md` update, and `codegraph sync` before `git sync`.

---

### Task 1: Phase 10 — Documents Migration & Metadata Endpoints

**Files:**
- Create: `migrations/client/0006_documents.sql`
- Create: `src/ops/mod.rs`

- [ ] **Step 1:** Create `documents` table (`id`, `company_id`, `doc_type`, `file_name`, `sha256_hex`, `linked_voucher_id`, `uploaded_by`, `created_at`).
- [ ] **Step 2:** Implement `POST /api/v1/documents` (register document metadata) and `GET /api/v1/documents` (list client documents).

---

### Task 2: Phase 11–12 — Production Hardening, Diagnostics & Readiness

**Files:**
- Modify: `src/ops/mod.rs`, `src/lib.rs`

- [ ] **Step 1:** Implement `GET /api/v1/ops/db-health` (pings Firm Control DB + active client DB if selected, returns latency/status).
- [ ] **Step 2:** Implement `GET /api/v1/ops/readiness` (verifies Firm Control DB connectivity and returns readiness summary).
- [ ] **Step 3:** Add unit tests for `validate_doc_type` and `validate_sha256_hex`.
- [ ] **Step 4:** Wire `pub mod ops;` and routes in `src/lib.rs`, run `cargo fmt`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, then `/requesting-code-review`.
