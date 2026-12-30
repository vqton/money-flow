---

description: "Task list for Inventory Module UX (030)"
---

# Tasks: Inventory Module UX (`030-inventory-misa-fast-ux`)

- [ ] T001 [P] Implement `src/trading/inventory_ops.rs` (`GET /api/v1/trading/inventory-balances`, `POST /api/v1/trading/inventory-vouchers` with `data-model.md` constraints: `InventoryVoucherLineInput.qty > 0`, `to_warehouse_id != warehouse_id` for `TRANSFER`, `counterpart_account_code` for `RECEIPT`/`ISSUE`, idempotency before period/stock lock, deterministic lock order), export in `src/trading/mod.rs`, register in `src/lib.rs`
- [ ] T002 [P] Add unit tests in `src/trading/inventory_ops.rs`
- [ ] T003 Add live PG integration test `inventory_balances_and_multiline_voucher_roundtrip` in `tests/trading_gl_integration.rs`
- [ ] T004 [P] Add `InventoryBalanceDto`, `InventoryVoucherPayload`, `InventoryVoucherResult`, `tradingApi.listInventoryBalances`, `tradingApi.postInventoryVoucher` in `frontend/src/api/client.ts`
- [ ] T005 Upgrade `InventoryListPage.tsx` (KPI bar, filters, 2 tabs: Movement Log + Stock On Hand), `InventoryFormPage.tsx` (multi-line Receipt/Issue/Transfer + live stock-on-hand + zero-GL notice), and `WorkspacePage.tsx` (`key={activeClient?.company_id ?? 'none'}`)
- [ ] T006 Update Vitest tests (`TradingForms.test.tsx`, `InventoryFormPage.test.tsx`)
- [ ] T007 Run Rust gate (`fmt`, `clippy`, `cargo test`, live PG test), frontend gate (`npm test`, `npm run build`), `/requesting-code-review`, live browser verification, and `codegraph sync`
