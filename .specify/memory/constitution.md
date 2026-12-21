<!--
Sync Impact Report:
- Version change: template (unversioned) -> 1.0.0
- Modified principles:
  - [PRINCIPLE_1_NAME] -> I. Financial Safety & Zero-Float Guarantee (NON-NEGOTIABLE)
  - [PRINCIPLE_2_NAME] -> II. Two-Plane Tenant Isolation & Server-Derived Identity (NON-NEGOTIABLE)
  - [PRINCIPLE_3_NAME] -> III. Unified Modular Monolith & Explicit Ownership
  - [PRINCIPLE_4_NAME] -> IV. Backend-First, Contract-Driven & Test-First Delivery
  - [PRINCIPLE_5_NAME] -> V. Vietnamese Statutory Fidelity & Non-Destructive Auditability
- Added sections: Technology Stack & Security Constraints, Development Workflow & Quality Gates
- Removed sections: None (all template placeholders replaced)
- Follow-up TODOs: None
-->

# accounting (`money-flow`) Constitution

## Core Principles

### I. Financial Safety & Zero-Float Guarantee (NON-NEGOTIABLE)
All monetary amounts, quantities, tax values, and account balances MUST use `rust_decimal::Decimal` on the backend and PostgreSQL `NUMERIC(18,4)` in the database; binary floating-point (`f32`/`f64`) is strictly prohibited for accounting values. Every journal voucher MUST enforce strict double-entry equilibrium (minimum 2 lines, non-negative amounts, no dual debit/credit on a single line, no zero lines, and `SUM(debit) == SUM(credit) > 0`). Closed accounting periods MUST reject posting or voiding operations with `422 PERIOD_CLOSED`.

### II. Two-Plane Tenant Isolation & Server-Derived Identity (NON-NEGOTIABLE)
The system MUST maintain strict separation between the Firm Control Plane (`migrations/control/`, provider users, sessions, client registry, operational audit) and the Client Accounting Plane (`migrations/client/`, one dedicated PostgreSQL database per client company keyed by Tax Code `MST`). The frontend MUST never select a database by name or connection string. Every client-scoped request MUST resolve its database pool through `ActiveClient::resolve` after verifying server-side session authentication and `status == "ACTIVE"`. User identity and roles (`is_system_admin`, tenant roles) MUST come exclusively from `GET /api/v1/auth/me`, never from client-supplied fields or `username` heuristics.

### III. Unified Modular Monolith & Explicit Ownership
The backend MUST follow the Unified Modular Monolith architecture organized by business capability (`src/firm/`, `src/accounting_core/`, `src/treasury/`, `src/trading/`, `src/reporting/`, `src/industries/`, `src/ops/`). Business modules MUST NOT directly manipulate General Ledger balances or bypass posting validation. Prefer minimal, explicit, pragmatic abstractions; do not introduce microservices, event sourcing everywhere, generic workflow engines, or speculative layers without documented justification.

### IV. Backend-First, Contract-Driven & Test-First Delivery
Required backend Actix Web endpoints, SQLx migrations, and automated tests MUST be verified before building or marking frontend views complete. `docs/api/openapi.yaml` and `frontend/src/api/schema.d.ts` MUST stay synchronized with actual backend routes and DTOs. Never mask API failures with silent hardcoded `SAMPLE_*` arrays—display an error `Alert` and default to `[]`. Frontend tests MUST assert observable DOM behavior via `renderToStaticMarkup` + mocked queries rather than superficial component-existence checks. Live PostgreSQL integration tests (`#[ignore]`) MUST clean up their own synthetic test markers so repeated runs are idempotent.

### V. Vietnamese Statutory Fidelity & Non-Destructive Auditability
Posted vouchers, voucher lines, and audit logs MUST never be physically deleted; corrections MUST use explicit reversal (`VOIDED` / reversing entry) with actor, server-assigned timestamp, and reason recorded atomically in the same transaction. Vietnamese statutory vocabulary and accounting regimes MUST follow Law 88/2015/QH13, Circular 99/2025/TT-BTC, and Circular 133/2016/TT-BTC; industry classification MUST never automatically determine the accounting regime. Unapproved accounting policies (e.g., inventory valuation costing method) MUST remain explicitly blocked/deferred rather than silently assumed.

## Technology Stack & Security Constraints

- **Backend:** Rust (2024 edition) + Actix Web 4 + SQLx 0.8 + PostgreSQL 16+ + `rust_decimal::Decimal` + Argon2id + HTTP-only `SameSite=Lax` sessions + `tracing`.
- **Frontend:** React 19 + TypeScript + Vite 6 + Ant Design 5 (`vi_VN`) + TanStack Query + React Hook Form + Zod + Vitest; call `queryClient.clear()` on every client switch and logout.
- **SQL & Security:** Use parameterized SQLx bindings (`$1..$N`) exclusively; never interpolate SQL strings. No secrets, real customer data, or credentials in code, tests, logs, or audit payloads.
- **Deployment:** Native on-premises, offline-capable runtime with no mandatory Docker or cloud service dependency.
- **File & Module Discipline:** Keep `unwrap()`/`expect()` out of non-test production code unless provably unreachable with a comment. Keep production `.rs` files cohesive and under ~500 lines where practical.

## Development Workflow & Quality Gates

- **Execution Loop:** Follow `PLAN -> THINK -> DO -> CHECK -> DISTILL`, completing one vertical slice at a time with TDD where applicable.
- **Backend Verification Gate:** Before declaring backend work done or syncing Git, run sequentially:
  - `cargo fmt --all --check`
  - `cargo clippy --all-targets -- -D warnings`
  - `cargo test`
  - Relevant live PostgreSQL integration tests (`-- --ignored`) when DB code is touched.
- **Frontend Verification Gate:** After any `frontend/src/` change, run `npm test` and `npm run build` in `frontend/`.
- **Review & Sync Gate:** Run independent code review (`/requesting-code-review`) when implementation finishes. Resolve all Critical/High/Medium findings and re-verify before running `codegraph sync`, updating `README.md` (when a phase completes), and syncing Git.
- **No Unverified Claims:** Never report a test as passed if it was skipped or ignored, and never claim statutory/production compliance without verified evidence and accountant sign-off.

## Governance

This constitution supersedes conflicting ad-hoc practices within Spec Kit workflows and complements `AGENTS.md` and `GEMINI.md` as the repository's operational rulebooks. Amendments MUST be documented with rationale, reviewed against existing architecture and financial-safety invariants, and versioned semantically:
- **MAJOR:** Backward-incompatible removal or redefinition of a core governance or financial-safety principle.
- **MINOR:** Addition of a new principle/section or materially expanded normative guidance.
- **PATCH:** Clarifications, typo fixes, or non-semantic refinements.

All PRs, specs (`/speckit-specify`), plans (`/speckit-plan`), tasks (`/speckit-tasks`), and code reviews MUST verify compliance with these principles.

**Version**: 1.0.0 | **Ratified**: 2026-12-21 | **Last Amended**: 2026-12-21
