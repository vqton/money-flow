# D01 — Design Discovery Report

**Project:** `accounting` (`d:\money-flow`)  
**Date:** 2026-12-18  
**Scope:** Read-only repository & product discovery for complete application screen design.

## 1. Existing Application State

- **Git & Branch:** `main` (clean except `.gitignore` / `dev.ps1` / `frontend/tsconfig.tsbuildinfo`). Latest commit: `1915f1c feat(frontend): scaffold React + TS + Vite + AntD shell`.
- **Backend (`src/`):** Unified Modular Monolith in Rust 2024 + Actix Web 4 + SQLx 0.8 + PostgreSQL 16.14 (`rust_decimal::Decimal` for all monetary values).
  - **Firm Control Plane (`src/firm/`):** `auth.rs`, `registry.rs`, `onboarding.rs`, `db.rs` — handles owner authentication, client registry (MST-keyed), DB provisioning, and onboarding.
  - **Client Accounting Plane:**
    - `src/accounting_core/`: `context.rs` (`ActiveClient`), `foundation.rs` (CoA, periods, config), `vouchers.rs` (double-entry vouchers, posting, reversal).
    - `src/treasury/`: Cash & bank receipts/payments, bank reconciliation.
    - `src/trading/`: Warehouses, items, purchases, sales, goods receipts/issues, transfers, stock counts, weighted-average costing.
    - `src/reporting/`: Trial balance, general ledger, financial statements, VAT declarations.
    - `src/industries/`: Construction & Services capability extensions.
    - `src/ops/`: Document repository, DB health, readiness checks.
- **Frontend (`frontend/src/`):**
  - `App.tsx`, `main.tsx`, `api/client.ts`, `api/client.test.ts`
  - `pages/LoginPage.tsx` (Auth login screen)
  - `pages/WorkspacePage.tsx` (Minimal shell with client selector & logout)
  - Stack: React 19, TypeScript, Vite 6, Ant Design 5 (`vi_VN`), TanStack Query, React Hook Form, Zod, Vitest.

## 2. Existing vs. Missing Capabilities

- **Existing Screens (2):**
  - `AUTH-001` (`LoginPage.tsx`) — basic login form.
  - `FIRM-SHELL-001` (`WorkspacePage.tsx`) — minimal workspace shell.
- **Missing Capabilities (UI):**
  - All Firm Control Plane management screens (Dashboard, Client List/Detail, Onboarding Wizard, DB Health, Audit Log).
  - All Client Accounting Plane operational screens (Workspace Dashboard, CoA, Periods, Opening Balances, Vouchers, Purchasing, Sales, Cash/Bank, AR/AP, Inventory, Tax, Financial Statements, Construction/Services extensions, Documents, Ops).

## 3. Assumptions & Open Decisions

1. **Initial Operator:** Single owner/accountant operates both Firm Control and Client Accounting planes; future multi-staff RBAC is deferred (P2) without blocking client isolation.
2. **Default Portfolio Priority:** Trading (70%) is P0/P1 priority; Construction (20%) and Services (10%) are P2 extension modules hidden unless enabled in client capabilities.
3. **Inventory Costing:** Weighted-average (company-wide or warehouse-specific) is configurable per client; negative stock blocked by default.
4. **Open Decision:** Exact statutory VAT declaration XML/export format (HTKK compatibility) requires Chief Accountant sign-off before Phase 8 UI implementation.
