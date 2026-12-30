# API Contract: Inventory Balances & Multi-Line Warehouse Vouchers

- `GET /api/v1/trading/inventory-balances` (`?warehouse_id=...` optional): `200 OK` returning `InventoryBalanceDto[]`, `401` unauthenticated.
- `POST /api/v1/trading/inventory-vouchers`:
  - `201 Created`: `{ movement_type, voucher (Option), total_qty, total_value, gl_impact, replayed: false }`.
  - `200 OK`: `{ ..., replayed: true }`.
  - `401`, `404`, `409` (idempotency mismatch), `422` (`PERIOD_CLOSED`, `INSUFFICIENT_STOCK`, `DETAIL_ACCOUNT_REQUIRED`, same warehouse).
