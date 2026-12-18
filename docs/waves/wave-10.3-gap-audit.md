# Wave 10.3 — Gap Audit & Current State (`main` @ `ee3355f`)

## 1. Existing Implementation
- **Backend (`src/trading/mod.rs`):** Trading domain module with `negative_stock_is_blocked` and `weighted_average_illustrative_case_matches` unit tests passing.
- **Frontend (`frontend/src/pages/trading/`, `frontend/src/pages/inventory/`):**
  - `PurchaseListPage`, `PurchaseFormPage`, `SalesListPage`, `SalesFormPage` wired to `tradingApi`.
  - `InventoryListPage`, `InventoryFormPage`, `InventoryValuationPage` still use local `useState` / static sample data.
- **UOM (`W103-02`):** Hardcoded `UOMS` was removed in Wave 10.2; `GET /api/v1/accounting/uoms` is not yet in `openapi.yaml` or `client.ts`.

## 2. Gaps & Proposed Sequence
1. Document 7 unresolved Inventory Valuation Policy decisions (`wave-10.3-inventory-policy-decisions.md`).
2. Add `mdmApi.listUoms()` in `frontend/src/api/client.ts` and wire `ItemsPage.tsx` UOM selector.
3. Wire `InventoryListPage.tsx` and `InventoryFormPage.tsx` to `inventoryApi.listMovements()` / `createMovement()` with loading & error `Alert`s (no silent sample fallback).
4. Sync `docs/api/openapi.yaml` with `/accounting/uoms`, `/accounting/purchases`, `/accounting/sales`, `/accounting/inventory`.
5. Defer automated COGS/GL posting until Inventory Valuation Policy is approved.
