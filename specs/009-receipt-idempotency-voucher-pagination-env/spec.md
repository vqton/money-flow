# Feature Specification: Goods Receipt Idempotency, Voucher Pagination & Env Sync

**Feature Branch**: `009-receipt-idempotency-voucher-pagination-env`

**Created**: 2026-12-28

**Status**: Draft

**Input**: User description: "#1 Fix idempotency of POST /api/v1/trading/receipts, #9 Paginate GET /api/v1/accounting/vouchers, #11 Sync .env.example with src/config.rs"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Idempotent Goods Receipt (`POST /api/v1/trading/receipts`) (Priority: P1)

As an accountant or API client, I want `POST /api/v1/trading/receipts` to accept and enforce an `idempotency_key` so retrying the same receipt request after a network timeout replays the original result (`200 OK`, `replayed: true`) instead of double-receiving inventory and distorting weighted-average cost.

**Why this priority**: Duplicate inventory receipts corrupt stock quantities, inventory valuation, and COGS.

**Independent Test**: Sending two `POST /api/v1/trading/receipts` requests with identical `idempotency_key` and payload creates exactly 1 `inventory_movements` row and increases `inventory_balances.qty_on_hand` once (`201 Created` then `200 OK` with `replayed: true`).

**Acceptance Scenarios**:

1. **Given** an authenticated user on an active client with open period, **When** `POST /api/v1/trading/receipts` is called with a fresh `idempotency_key`, **Then** the system records 1 receipt movement, updates inventory balance once, and returns `201 Created`.
2. **Given** the same `idempotency_key` is sent again for the same client, **When** `POST /api/v1/trading/receipts` is called, **Then** the system returns `200 OK` (`replayed: true`) with the original balance without modifying stock again.
3. **Given** an empty or whitespace `idempotency_key`, **When** `POST /api/v1/trading/receipts` is called, **Then** the system rejects with `422 Unprocessable Entity`.

---

### User Story 2 - Paginated Voucher Listing (`GET /api/v1/accounting/vouchers`) (Priority: P1)

As an accountant reviewing a client with more than 100 posted vouchers in a fiscal year, I want `GET /api/v1/accounting/vouchers` to support pagination parameters (`limit`, `offset`, or `page`) and metadata so the UI and API clients can retrieve every voucher without silent truncation at 100 rows.

**Why this priority**: Silent `LIMIT 100` truncation hides older vouchers in active SMEs and breaks audit completeness.

**Independent Test**: Creating > 2 vouchers and querying `GET /api/v1/accounting/vouchers?limit=2&offset=0` and `offset=2` returns non-overlapping slices in deterministic order (`posting_date DESC, id DESC`), while existing bare `GET /api/v1/accounting/vouchers` remains backwards-compatible or cleanly synced with OpenAPI and frontend.

**Acceptance Scenarios**:

1. **Given** 5 vouchers in a client, **When** `GET /api/v1/accounting/vouchers?limit=2&offset=2` is called, **Then** the system returns the 3rd and 4th vouchers in descending `(posting_date, id)` order.
2. **Given** invalid pagination bounds (e.g., `limit <= 0` or `limit > 500` or `offset < 0`), **When** called, **Then** the system rejects with `422` or clamps safely per contract.
3. **Given** the Voucher List UI, **When** navigating pages, **Then** the frontend passes pagination parameters and displays total/next-page controls matching the updated OpenAPI contract.

---

### User Story 3 - Synchronized `.env.example` Configuration (Priority: P2)

As a DevOps engineer deploying `money-flow` on-premises, I want `.env.example` to match the exact environment variables read by `AppConfig` so copying `.env.example` to `.env` starts the server cleanly without obsolete SQLite variables.

**Why this priority**: Prevents deployment misconfiguration and startup failures on fresh servers.

**Independent Test**: Starting the server with only the variables defined in `.env.example` succeeds and connects to `CONTROL_DATABASE_URL`.

**Acceptance Scenarios**:

1. **Given** a fresh `.env` copied from `.env.example`, **When** `AppConfig::from_env()` loads configuration, **Then** every config field (`bind_addr`, `control_database_url`, `cookie_secure`, `document_storage_dir`) is explicitly documented and matched in `.env.example`.

---

### Edge Cases

- **Legacy Callers Omitting `idempotency_key` vs Strict Validation**: `idempotency_key` MUST be required (or rejected with `422` if blank) on `POST /api/v1/trading/receipts` to prevent accidental unkeyed double-posts.
- **Backwards-Compatible Voucher Response**: Returning `X-Total-Count` header (or paginated wrapper `{ items, total, limit, offset }`) MUST stay synchronized across backend handler, `openapi.yaml`, `schema.d.ts`, `client.ts`, and `VoucherListPage.tsx`.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST persist and enforce a unique `(company_id, idempotency_key)` constraint on `inventory_movements` for `POST /api/v1/trading/receipts`, returning `201 Created` on first post and `200 OK` (`replayed: true`) on replay.
- **FR-002**: System MUST support `limit` (default `50`, max `500`) and `offset` (default `0`, `>= 0`) query parameters on `GET /api/v1/accounting/vouchers` and expose total count (`X-Total-Count` header or response metadata) synchronized with `docs/api/openapi.yaml` and frontend `VoucherListPage.tsx`.
- **FR-003**: `.env.example` MUST match every environment variable consumed by `src/config.rs` (`BIND_ADDR`, `CONTROL_DATABASE_URL`, `COOKIE_SECURE`, `DOCUMENT_STORAGE_DIR`, `SEED_DEV_PASSWORD` optional) with zero obsolete SQLite variables.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Duplicate `POST /api/v1/trading/receipts` calls with the same `idempotency_key` result in `COUNT(*) == 1` movement row, verified by integration test.
- **SC-002**: `GET /api/v1/accounting/vouchers?limit=N&offset=M` retrieves all vouchers across pages with zero missing/duplicate rows, verified by unit/HTTP test and Vitest.
- **SC-003**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm test`, and `npm run build` all pass 100%.
