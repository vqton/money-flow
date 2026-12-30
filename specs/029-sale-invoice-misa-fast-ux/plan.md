# Implementation Plan: Multi-Line Sales Invoice & E-Invoice UX

**Branch**: `029-sale-invoice-misa-fast-ux` | **Date**: 2026-12-30 | **Spec**: [spec.md](./spec.md)

## Summary
Add `POST /api/v1/trading/sale-invoices` in `src/trading/sale_invoice.rs` and upgrade `frontend/src/pages/trading/SalesFormPage.tsx` to a 3-tab MISA AMIS / FAST Business multi-line UX with `CREDIT`/`CASH`/`BANK` modes, `OUTPUT` XML e-invoice import, deadlock-free `item_id` stock locking, and idempotency before stock/period checks.

## Technical Context
Rust 2024 + Actix Web 4 + SQLx 0.8 + `rust_decimal::Decimal` + PostgreSQL 16+; React 19 + TypeScript 5 + Ant Design 5 + TanStack Query + Vitest.

## Constitution Check
PASS (zero float, `ActiveClient::resolve`, `post_voucher_with_einvoice_in_tx`, `ensure_open_period` before stock lock, idempotency before period/stock lock, zero regressions to `POST /api/v1/trading/sales`).

## Project Structure
- `src/trading/sale_invoice.rs`, `src/trading/mod.rs`, `src/lib.rs`, `tests/trading_gl_integration.rs`
- `frontend/src/api/client.ts`, `frontend/src/pages/trading/SalesFormPage.tsx`, `frontend/src/pages/trading/TradingForms.test.tsx`
