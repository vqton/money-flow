---

description: "Task list for Multi-Line Sales Invoice (029)"
---

# Tasks: Multi-Line Sales Invoice (`029-sale-invoice-misa-fast-ux`)

- [ ] T001 [P] Implement `src/trading/sale_invoice.rs` (`SaleInvoiceRequest`, `SaleInvoiceLineInput`, `post_sale_invoice` with `data-model.md` constraints: `SaleInvoiceLineInput.qty > 0`, `unit_price >= 0`, `131*`/`111*`/`112*` guards, idempotency before `ensure_open_period`/stock lock, ascending `item_id` `FOR UPDATE`), export in `src/trading/mod.rs`, register in `src/lib.rs`
- [ ] T002 [P] Add unit tests in `src/trading/sale_invoice.rs`
- [ ] T003 Add live PG integration test `sale_invoice_multiline_credit_cash_idempotency_and_stock_guard` in `tests/trading_gl_integration.rs`
- [ ] T004 [P] Add `SaleInvoiceLinePayload`, `SaleInvoicePayload`, `SaleInvoiceResult`, `tradingApi.postSaleInvoice` in `frontend/src/api/client.ts`
- [ ] T005 Upgrade `frontend/src/pages/trading/SalesFormPage.tsx` to 3-tab multi-line MISA/FAST UX (`CREDIT`/`CASH`/`BANK`, `OUTPUT` XML HĐĐT import, `BigInt` banker's-rounding VAT, `OPEN`/`CLOSED`/`UNMATCHED` period lock, inline error `Alert`s)
- [ ] T006 Update `frontend/src/pages/trading/TradingForms.test.tsx` for multi-line `SalesFormPage`
- [ ] T007 Run Rust gate (`fmt`, `clippy`, `cargo test`, live PG test), frontend gate (`npm test`, `npm run build`), `/requesting-code-review`, live browser verification, and `codegraph sync`
