# Feature Specification: UC-10 Bank Account GL Derivation & Inventory Movements List

**Feature Branch**: `main`

**Created**: 2026-12-22

**Status**: Draft

**Input**: User description: "Wave 10.16b — UC-10 Bank Account GL Derivation (`bank_account_id` in AR receipts & AP payments), Inventory Movements List endpoint (`GET /api/v1/trading/movements`), and Legacy PG Test Sync (`wave_10_9`, `wave_10_7` calling `closing-entries` before `close`)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Bank Account GL Derivation for AR Receipts & AP Payments (UC-10) (Priority: P1)

An accountant recording a customer receipt (`POST /api/v1/treasury/ar/receipts`) or supplier payment (`POST /api/v1/treasury/ap/payments`) selects a configured company bank account (`bank_account_id`), and the system automatically derives the corresponding GL bank account (`112*`) from that client's `bank_accounts` master data rather than requiring manual GL code entry.

**Why this priority**: Completes the final unimplemented backend use case (`UC-10`) in `SPEC-PROD-GAP-UC01-UC12.md`, ensuring treasury cash/bank postings always map to the configured statutory `112*` sub-account.

**Independent Test**: Create a bank account with `gl_account_code = "1121"`, post an AR receipt with `bank_account_id` (and no `cash_account_code`), and verify the posted GL voucher debits `1121` and credits `131` while updating `ar_ap_ledger`.

**Acceptance Scenarios**:

1. **Given** an active client company has a bank account (`id = B1`, `gl_account_code = "1121"`), **When** an authenticated user posts `POST /api/v1/treasury/ar/receipts` with `bank_account_id = B1` and `cash_account_code = null`, **Then** the system posts a `201` voucher debiting `1121` and crediting `131`.
2. **Given** an active client company has a bank account (`id = B1`, `gl_account_code = "1122"`), **When** an authenticated user posts `POST /api/v1/treasury/ap/payments` with `bank_account_id = B1`, **Then** the system posts a `201` voucher debiting `331` and crediting `1122`.
3. **Given** `bank_account_id` does not exist in the active client's `bank_accounts` (including another tenant's `bank_account_id`), **When** posting a receipt or payment, **Then** the system rejects with `404 Not Found` and creates no voucher or subledger entry.
4. **Given** both `bank_account_id` (`gl_account_code = "1121"`) and a conflicting `cash_account_code = "1111"` are supplied, **When** posting a receipt or payment, **Then** the system rejects with `422 Unprocessable Entity`.

---

### User Story 2 - Inventory Movements List Endpoint (`GET /api/v1/trading/movements`) (Priority: P2)

An accountant opening the Inventory Movements screen (`Kho > Nhập / Xuất / Chuyển`) retrieves a chronological list of posted inventory movements (`RECEIPT`, `ISSUE`, `RETURN_OUT`, `RETURN_IN`, `TRANSFER_OUT`, `TRANSFER_IN`) for the active client company, including warehouse name, item SKU/name, linked voucher number, quantity, unit cost, total value, and status.

**Why this priority**: Unblocks the live `404 Not Found` error observed on `Kho > Nhập / Xuất / Chuyển` during browser verification and provides the backend contract required for Wave 10.17 Frontend alignment.

**Independent Test**: Post a multi-line purchase invoice and warehouse transfer, call `GET /api/v1/trading/movements`, and verify all `RECEIPT` / `TRANSFER_*` rows for the active company are returned with exact decimal quantities/values and `401` is returned when unauthenticated.

**Acceptance Scenarios**:

1. **Given** an unauthenticated request, **When** calling `GET /api/v1/trading/movements`, **Then** the system returns `401 Unauthorized`.
2. **Given** an authenticated user with an active client having posted receipts, issues, returns, and transfers, **When** calling `GET /api/v1/trading/movements`, **Then** the system returns `200 OK` with movement rows scoped to `company_id`, ordered newest-first (`movement_date DESC, id DESC`, limit `200`).

---

### User Story 3 - Legacy PostgreSQL Integration Test Alignment (`wave_10_9`, `wave_10_7`) (Priority: P3)

Pre-Wave-10.15 PostgreSQL integration tests (`wave_10_9_trading_gl_ar_ap_reconciliation_roundtrip` and `wave_10_7_reversal_triggers_period_lock_and_concurrent_receipt`) reflect the Wave 10.15 statutory rule that `5xx..8xx` P&L accounts must be closed (`911 -> 4212`) before closing an accounting period (`POST /api/v1/accounting/periods/{code}/close`).

**Why this priority**: Restores 100% passing status across the full PostgreSQL integration test suite without weakening any Wave 10.15 period-closing control.

**Independent Test**: Run `cargo test --test trading_gl_integration -- --ignored` and `cargo test --test db_integrity -- --ignored` and verify all tests pass.

**Acceptance Scenarios**:

1. **Given** an open period with unclosed `5xx..8xx` balances, **When** calling `close` before `closing-entries`, **Then** `close` returns `422` (`CLOSING_ENTRIES` blocked); after calling `POST /api/v1/accounting/periods/{code}/closing-entries`, `close` returns `200 OK`.

---

### Edge Cases

- What happens when `bank_accounts.gl_account_code` is not a valid `111*`/`112*` account or is inactive? System rejects with `422 Unprocessable Entity`.
- What happens when `bank_account_id` is `null` and `cash_account_code` is `null`? System defaults to `"1111"` (backward compatible).
- What happens on idempotent replay (`idempotency_key` reused) for a receipt/payment using `bank_account_id`? Returns `200 OK` (`replayed: true`) with the original voucher.
- What happens on `GET /api/v1/trading/movements` for standalone transfers where `voucher_id IS NULL`? Row is still returned with `voucher_id: null`, `voucher_number: null`, `status: "POSTED"`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `CustomerReceiptRequest` and `SupplierPaymentRequest` MUST accept optional `bank_account_id: Option<i64>`.
- **FR-002**: When `bank_account_id` is provided, the server MUST query `bank_accounts` scoped by `company_id = ActiveClient.company_id AND id = $2`, return `404 Not Found` if missing, reject with `422` if `cash_account_code` conflicts with `gl_account_code`, and validate `gl_account_code` starts with `111` or `112`.
- **FR-003**: `GET /api/v1/trading/movements` MUST require `AuthenticatedUser` + `ActiveClient`, return `company_id`-scoped movements joined with `warehouses`, `items`, and `LEFT JOIN vouchers`, and be documented in `docs/api/openapi.yaml`.
- **FR-004**: `wave_10_9_trading_gl_ar_ap_reconciliation_roundtrip` and `wave_10_7_reversal_triggers_period_lock_and_concurrent_receipt` MUST execute `POST /api/v1/accounting/periods/2026-12/closing-entries` before `POST /api/v1/accounting/periods/2026-12/close`.

### Key Entities

- **BankAccount (`bank_accounts`)**: `id`, `company_id`, `account_number`, `bank_name`, `gl_account_code` (`112*`).
- **InventoryMovement (`inventory_movements`)**: `id`, `company_id`, `warehouse_id`, `item_id`, `voucher_id` (nullable for transfers), `movement_type`, `movement_date`, `qty`, `unit_cost`, `total_value`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass with 0 warnings and 0 failures.
- **SC-002**: All PostgreSQL integration suites (`trading_gl_integration`, `db_integrity`, `sales_return_integration`, `ar_ap_allocation_integration`, `period_closing_integration`, `reporting_integration`) pass 100%.
- **SC-003**: `docs/api/openapi.yaml` matches all new/updated endpoints and request/response schemas.

## Assumptions

- Existing `bank_accounts` table and `POST /api/v1/treasury/bank-accounts` endpoint are reused without schema changes.
- Frontend alignment (`inventoryApi.listMovements` URL update and `bank_account_id` selector) is deferred to Wave 10.17.
