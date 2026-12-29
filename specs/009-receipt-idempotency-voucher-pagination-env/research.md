# Research: Goods Receipt Idempotency, Voucher Pagination & Env Sync

## Decisions

1. **Goods Receipt Idempotency (`POST /api/v1/trading/receipts`):**
   - **Decision:** Add `idempotency_key VARCHAR(128) NULL` + partial unique index `(company_id, idempotency_key) WHERE idempotency_key IS NOT NULL` on `inventory_movements` (`0019_receipt_idempotency.sql`), and make `idempotency_key: String` required on `GoodsReceiptRequest`.
   - **Rationale:** Matches existing `vouchers` & `warehouse_transfers` idempotency pattern; checking `inventory_movements` *before* `ensure_open_period` guarantees retries after period close still replay `200 OK`.

2. **Voucher Pagination (`GET /api/v1/accounting/vouchers`):**
   - **Decision:** Accept `?limit=50&offset=0` (`limit` in `1..=500`, `offset >= 0`, `422` otherwise), keep JSON array body (`Vec<VoucherDto>`) for backwards compatibility with existing callers/tests, and return `X-Total-Count` header.
   - **Rationale:** Preserves all existing integration tests expecting `Vec<VoucherDto>` while giving `VoucherListPage.tsx` exact server-side pagination + total count.

3. **`.env.example` Alignment:**
   - **Decision:** Replace obsolete SQLite variables in `.env.example` with `BIND_ADDR`, `CONTROL_DATABASE_URL`, `COOKIE_SECURE`, `DOCUMENT_STORAGE_DIR`, and `RUST_LOG`.
