---

description: "Task list for Service Sale Voucher (Bán dịch vụ)"
---

# Tasks: Service Sale Voucher (Bán dịch vụ)

- [ ] T001 [P] Add `src/trading/service_sales.rs` (`ServiceSaleRequest` referencing `data-model.md` `ServiceSaleRequest.customer_id`, `payment_mode`, `debit_account_code`, `cash_account_code`, `idempotency_key`, `lines`, and `ServiceSaleLineInput.amount > 0`, `vat_rate`, `credit_account_code`, `vat_account_code`), export in `src/trading/mod.rs`, register in `src/lib.rs`
- [ ] T002 [P] Add unit tests in `src/trading/service_sales.rs` (`CREDIT`/`CASH`/`BANK`, `KCT`/`0/5/8/10`, `131*`/`111*`/`112*` prefix guards, `amount <= 0` / empty `lines` rejections)
- [ ] T003 Add live PG integration test `service_sale_credit_cash_idempotency_and_void_roundtrip` in `tests/trading_gl_integration.rs`
- [ ] T004 [P] Add `ServiceSaleLinePayload`, `ServiceSalePayload`, `ServiceSaleResult`, `tradingApi.postServiceSale` in `frontend/src/api/client.ts`
- [ ] T005 [P] Add `ACC-SAL-004` (`/service-sales/new`, `Bán dịch vụ`) in `frontend/src/components/AppShell.tsx` and `frontend/src/pages/WorkspacePage.tsx`
- [ ] T006 Implement `frontend/src/pages/trading/ServiceSaleFormPage.tsx` (3 tabs, `OUTPUT` XML HĐĐT import, `BigInt` banker's-rounding VAT parity, `OPEN`/`CLOSED`/`UNMATCHED` period lock, inline error `Alert`s)
- [ ] T007 Add Vitest tests for `ServiceSaleFormPage` in `frontend/src/pages/trading/TradingForms.test.tsx`
- [ ] T008 Run sequential Rust gate (`fmt`, `clippy`, `cargo test`, live PG test), frontend gate (`npm test`, `npm run build`), `/requesting-code-review`, live browser verification, and `codegraph sync`
