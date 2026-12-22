# Research: UC-10 Bank Account GL Derivation & Inventory Movements List

## Decision 1: Bank Account GL Derivation (`UC-10`)
- **Finding:** `bank_accounts` already exists in `migrations/client/` (`id`, `company_id`, `account_number`, `bank_name`, `gl_account_code`), and `POST /api/v1/treasury/bank-accounts` + `GET /api/v1/treasury/bank-accounts` are implemented in `src/treasury/mod.rs`.
- **Decision:** Add optional `bank_account_id: Option<i64>` to `CustomerReceiptRequest` and `SupplierPaymentRequest` (`#[serde(default)]`). Inside the transaction, if `bank_account_id` is `Some(id)`, query `SELECT gl_account_code FROM bank_accounts WHERE company_id = $1 AND id = $2`. Return `404` if missing, `422` if `cash_account_code` is also supplied and differs from `gl_account_code`, and validate `gl_account_code` with `validate_cash_or_bank_account` (`111*` or `112*`).
- **Rationale:** Zero schema migration needed; preserves backward compatibility when `bank_account_id` is omitted; enforces tenant isolation via `company_id`.

## Decision 2: Inventory Movements List (`GET /api/v1/trading/movements`)
- **Finding:** `frontend/src/api/client.ts` currently calls `GET /api/v1/accounting/inventory` which returns `404 Not Found`. All Trading endpoints live under `/api/v1/trading/*`.
- **Decision:** Add `GET /api/v1/trading/movements` in `src/trading/mod.rs` (matching `GET /api/v1/trading/purchases` and `GET /api/v1/trading/sales`), joining `inventory_movements`, `warehouses`, `items`, and `LEFT JOIN vouchers` (for nullable transfer `voucher_id`), scoped by `company_id`, ordered `movement_date DESC, id DESC`, `LIMIT 200`.
- **Rationale:** Keeps all trading/inventory endpoints consistently under `/api/v1/trading/*`; frontend `inventoryApi` alignment will be done in Wave 10.17.

## Decision 3: Legacy PG Tests (`wave_10_9`, `wave_10_7`)
- **Finding:** `wave_10_9_trading_gl_ar_ap_reconciliation_roundtrip` (`tests/trading_gl_integration.rs:689`) and `wave_10_7_reversal_triggers_period_lock_and_concurrent_receipt` (`tests/db_integrity.rs:493`) call `POST /api/v1/accounting/periods/2026-12/close` without closing `5xx..8xx` P&L accounts first, which Wave 10.15 made a blocking check (`CLOSING_ENTRIES`).
- **Decision:** Call `POST /api/v1/accounting/periods/2026-12/closing-entries` before `close` in both tests (and assert `close` returns `422` prior to `closing-entries`).
- **Rationale:** Preserves Wave 10.15 statutory enforcement without weakening period-closing checks.
