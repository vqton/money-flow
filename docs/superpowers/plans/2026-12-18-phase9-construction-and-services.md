# Phase 9 — Construction & Services Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement **Phase 9 — Construction & Services** operational modules in `accounting` (`src/industries/`), supporting construction projects/contracts/WIP costs and service contracts/milestones, while keeping `accounting_core` as the sole GL posting authority.

**Architecture:** Unified Modular Monolith (`src/industries/`). Operational records live in `migrations/client/0005_construction_services.sql` with `company_id` isolation and `DECIMAL(18,4)` amounts.

**Tech Stack:** Rust 2024, Actix Web 4, SQLx 0.8 (`mysql`), `rust_decimal`, `chrono`.

## Global Constraints

- Zero `unwrap()`/`expect()` in non-test code.
- Parameterized SQLx queries only.
- `rust_decimal::Decimal` for all contract/cost/milestone amounts.
- Run `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, then `/requesting-code-review` before `git sync`.

---

### Task 1: Construction & Services Client Migration

**Files:**
- Create: `migrations/client/0005_construction_services.sql`

- [ ] **Step 1:** Create `construction_projects` (`id`, `company_id`, `code`, `name`, `contract_value`, `status`), `project_costs` (`id`, `company_id`, `project_id`, `cost_type` [`MATERIAL`|`LABOR`|`SUBCONTRACTOR`|`OVERHEAD`], `amount`, `cost_date`), and `service_contracts` (`id`, `company_id`, `code`, `customer_id`, `title`, `contract_value`, `status`).

---

### Task 2: Construction & Services Endpoints

**Files:**
- Create: `src/industries/mod.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1:** Implement `POST/GET /api/v1/construction/projects`, `POST /api/v1/construction/projects/{id}/costs`, and `GET /api/v1/construction/projects/{id}/wip-summary` (exact `Decimal` total WIP cost vs contract value).
- [ ] **Step 2:** Implement `POST/GET /api/v1/services/contracts`.
- [ ] **Step 3:** Add unit tests for `cost_type` validation and WIP margin calculation.
- [ ] **Step 4:** Wire `pub mod industries;` and routes in `src/lib.rs`, then run `cargo fmt`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, and `/requesting-code-review`.
