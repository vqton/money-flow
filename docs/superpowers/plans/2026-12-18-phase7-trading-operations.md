# Phase 7 — Trading Operations Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement **Phase 7 — Trading Operations** in `accounting`: warehouses, products/items, goods receipts & issues, moving weighted-average inventory valuation, negative stock blocking, and inventory-to-GL reconciliation.

**Architecture:** Unified Modular Monolith (`src/trading/`). All inventory quantities and unit/total costs use `rust_decimal::Decimal` (`DECIMAL(18,4)` in MariaDB). Stock movements update `inventory_balances` atomically inside `sqlx::Transaction`.

**Tech Stack:** Rust 2024, Actix Web 4, SQLx 0.8 (`mysql`), `rust_decimal`, `chrono`.

## Global Constraints

- Zero `unwrap()`/`expect()` in non-test code.
- Parameterized SQLx queries only.
- `rust_decimal::Decimal` for all quantities, unit costs, and total values (never `f32`/`f64`).
- Negative stock blocked by default (`422 Unprocessable Entity`).
- Run `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings` sequentially, then `/requesting-code-review` before `git sync`.

## Review Focus

- Moving weighted-average calculation: `(existing_value + receipt_value) / (existing_qty + receipt_qty)` with exact `Decimal`.
- Issue when `qty > available_qty` rejected with `422 UnprocessableEntity("INSUFFICIENT_STOCK")`.
- Concurrent stock issues serialized with `SELECT ... FOR UPDATE` on `inventory_balances`.
- `inventory_movements` and `inventory_balances` updated atomically in one transaction.

---

### Task 1: Trading & Inventory Client Migration

**Files:**
- Create: `migrations/client/0004_trading_inventory.sql`

- [ ] **Step 1:** Create `warehouses`, `items`, `inventory_balances`, and `inventory_movements` tables with `DECIMAL(18,4)` for quantities/costs/values and `company_id` isolation.

---

### Task 2: Warehouses, Items & Weighted-Average Costing Engine

**Files:**
- Create: `src/trading/mod.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1:** Implement pure `Decimal` weighted-average helpers (`compute_weighted_average_cost`, `compute_issue_cost`) + unit tests (including the illustrative test: `100 × 10,000 + 100 × 12,000 → avg 11,000; issue 150 → 1,650,000; remaining 50 = 550,000`).
- [ ] **Step 2:** Implement `POST/GET /api/v1/trading/warehouses`, `POST/GET /api/v1/trading/items`.
- [ ] **Step 3:** Implement `POST /api/v1/trading/receipts` (goods receipt, updates weighted-average balance), `POST /api/v1/trading/issues` (goods issue, `FOR UPDATE` lock, blocks negative stock), and `GET /api/v1/trading/reconciliation` (inventory valuation vs GL `156`).
- [ ] **Step 4:** Wire `pub mod trading;` and routes in `src/lib.rs`.
- [ ] **Step 5:** Run `cargo fmt`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, then `/requesting-code-review`.
