---
description: "Actionable task list for 009-receipt-idempotency-voucher-pagination-env"
---

# Tasks: Goods Receipt Idempotency, Voucher Pagination & Env Sync

**Input**: Design documents from `/specs/009-receipt-idempotency-voucher-pagination-env/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/openapi-delta.yaml`

- [x] T001 [US1] Create `migrations/client/0019_receipt_idempotency.sql` adding `idempotency_key VARCHAR(128) NULL` and partial unique index on `inventory_movements (company_id, idempotency_key)`
- [x] T002 [US1] Add `idempotency_key` to `GoodsReceiptRequest`, enforce non-empty `422`, check replay/conflict (`200` / `409`) inside `tx` before `ensure_open_period`, and pass deterministic `gr-{key}` to `post_voucher_in_tx` in `src/trading/mod.rs` (+ unit test for blank key / validation)
- [x] T003 [US2] Add `ListVouchersQuery { limit, offset }` (`1..=500`, `>= 0`, `422` otherwise) + `X-Total-Count` header to `list_vouchers` in `src/accounting_core/vouchers.rs` (+ unit test for pagination bounds)
- [x] T004 [P] [US2] Update `docs/api/openapi.yaml`, `frontend/src/api/client.ts` (`glApi.listVouchersPage`), and `frontend/src/pages/gl/VoucherListPage.tsx` (server-side AntD `pagination`, plus Vitest test)
- [x] T005 [P] [US3] Sync `.env.example` with `src/config.rs` (`BIND_ADDR`, `CONTROL_DATABASE_URL`, `COOKIE_SECURE`, `DOCUMENT_STORAGE_DIR`, `RUST_LOG`)
- [x] T006 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and `cd frontend; npm test && npm run build`
- [x] T007 Run `/requesting-code-review`, `codegraph sync`, commit & `git sync`
