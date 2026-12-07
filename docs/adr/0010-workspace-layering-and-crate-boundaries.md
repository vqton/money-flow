# ADR-0010: Workspace Layering and Crate Boundaries

**Date:** `2026-12-07`  
**Status:** Proposed

## Context
The earlier architecture draft (`STRUCTURE.md` v1) proposed `crates/shared`, 6 `crates/infrastructure/*` crates, and 12+ `crates/modules/*` crates. For a 20-user on-premise modular monolith targeting `01/07/2027`, 19+ Cargo crates create unnecessary compile-time overhead, trait boilerplate, and circular-dependency friction during rapid `P0–P7` delivery.

## Decision
1. **Layering by Responsibility Crate:** Structure the workspace into 6 focused library crates (`domain`, `app`, `store-sqlite`, `sync`, `api`, `testkit`) and 2 binaries (`apps/server`, `apps/tools`).
2. **BRD Modules as Subfolders:** Business modules (`gl`, `cash`, `ap`, `ar`, `inv`, `fa`, `pay`, `tax`, `cost`, `close`, `practice`, `mig`) live as module directories inside `crates/domain/src/` and `crates/app/src/`.
3. **Hard Dependency Enforcement:** `domain` depends only on `rust_decimal`, `serde`, `uuid`, `thiserror` (no I/O, no clock, no async, no `axum`/`rusqlite`). `app` depends only on `domain` (plus error/ID types). Enforced via `deny.toml` and automated `cargo metadata` layering tests.

## Rejected Alternative
- **Crate-per-Module (`crates/modules/*`):** Rejected for Phase 1 due to high workspace maintenance cost and cross-module DTO/trait churn before module boundaries stabilize.

## Reversal Condition
- Split an individual BRD module (e.g., `tax` or `payroll`) into its own crate via a new ADR only if compile-time isolation or independent team ownership genuinely requires enforcing a hard crate boundary.
