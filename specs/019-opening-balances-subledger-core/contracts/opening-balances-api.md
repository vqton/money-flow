# API Contracts: `019-opening-balances-subledger-core`

## 1. `POST /api/v1/accounting/opening-balances`
- **Auth**: Session cookie + `X-Client-Context` (`CHIEF_ACCOUNTANT` / `ADMIN`).
- **Responses**:
  - `201 Created` (new cutover posted) / `200 OK` (`replayed: true` on identical `idempotency_key` + payload)
  - `409 Conflict` (same `idempotency_key` with different payload)
  - `422 Unprocessable Entity` (`CONTROL_ACCOUNT_REQUIRES_SUBLEDGER`, `PERIOD_CLOSED`, `UNBALANCED_VOUCHER`, `OPENING_REPLACEMENT_BLOCKED`, negative qty/value, unknown partner/item/warehouse)

## 2. `GET /api/v1/accounting/opening-balances`
- **Auth**: Session cookie + `X-Client-Context`.
- **Responses**:
  - `200 OK`: `OpeningBalancesSnapshotDto` (`rows`, `ar_ap_items`, `inventory_items`, `posting_date`, `voucher_id`).
