# Implementation Plan: Inventory Module UX & Multi-Line Warehouse Operations

**Branch**: `030-inventory-misa-fast-ux` | **Date**: 2026-12-30 | **Spec**: [spec.md](./spec.md)

## Summary
Add `GET /api/v1/trading/inventory-balances` and `POST /api/v1/trading/inventory-vouchers` in `src/trading/inventory_ops.rs`, and upgrade `InventoryListPage.tsx`, `InventoryFormPage.tsx`, and `InventoryValuationPage.tsx` to MISA AMIS / FAST Business UX.

## Constitution Check
PASS (zero float `Decimal`/`BigInt`, `ActiveClient::resolve`, `ensure_open_period` before stock lock, idempotency before period/stock lock, zero GL for `TRANSFER`, backward-compatible existing endpoints).
