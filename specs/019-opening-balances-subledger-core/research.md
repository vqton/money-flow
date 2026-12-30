# Research & Design Decisions: `019-opening-balances-subledger-core`

## 1. Control Account Enforcement & Roll-Up
- **Decision:** Reject direct GL `rows` on control accounts (`131*`, `331*`, `151`, `152`, `153`, `155`, `156`, `157`, `158`) with `422 CONTROL_ACCOUNT_REQUIRES_SUBLEDGER` in `validate_opening_rows`. Aggregate `ar_ap_items` (`debit`/`credit` VND = `foreign_amount * exchange_rate` rounded to 4 decimals) and `inventory_items` (`total_value` as `debit` on `account_code`) into the `OPENING_BALANCES` GL voucher inside the same transaction.
- **Rationale:** Guarantees $\text{GL Control Balance} \equiv \sum \text{Subledger Opening Items}$ from Day 1, and preserves compatibility with `seed_demo_company.rs` (which posts only `1111`, `1121`, `211`, `4111`).

## 2. AR/AP & Inventory Subledger Persistence
- **Decision:**
  - **AR/AP (`ar_ap_items`):** Insert into `ar_ap_ledger` (`partner_type`, `partner_id`, `voucher_id`, `posting_date`, `amount`, `direction`: `'INCREASE'` for normal balance `CUSTOMER` debit / `SUPPLIER` credit, `'DECREASE'` for advances `CUSTOMER` credit / `SUPPLIER` debit, plus `currency_code`, `foreign_amount`, `exchange_rate`), AND record structured rows in `opening_ar_ap_items` (`0023_opening_subledger.sql`) so `GET /api/v1/accounting/opening-balances` returns exact `reference_no` and `account_code`.
  - **Inventory (`inventory_items`):** Lock `accounting_periods FOR UPDATE`, then `inventory_balances FOR UPDATE`, upsert `(qty_on_hand, total_value)` in `inventory_balances`, insert `'OPENING'` row into `inventory_movements` (`voucher_id`, `source_ref`), and record structured rows in `opening_inventory_items`.
- **Rationale:** Reuses existing `ar_ap_ledger`, `inventory_balances`, and `inventory_movements` so `list_open_invoices`, `ar_ap_aging`, `ar_ap_reconciliation`, `recalculate_period_cost`, and `trading_reconciliation` work out of the box.

## 3. Idempotency (`200`/`409`) & Safe Replacement (`FULL_REVERSAL`)
- **Decision:**
  - Require or generate `idempotency_key`; catch `23505` on `vouchers(company_id, idempotency_key)` -> rollback `tx`, re-query existing opening snapshot, return `200 OK` if canonical payload matches or `409 Conflict` if different.
  - When a prior active `OPENING_BALANCES` voucher exists (and no idempotency match): check for any non-opening `POSTED` vouchers, `ar_ap_allocations`, or non-`OPENING` `inventory_movements`; if any exist -> `422 OPENING_REPLACEMENT_BLOCKED`. Otherwise, atomically create a `FULL_REVERSAL` contra voucher, reverse `ar_ap_ledger` + `inventory_balances` + `inventory_movements`, mark the prior opening voucher `REVERSED`, and post the new cutover.
- **Rationale:** Preserves non-destructive audit trail (Law 88/2015/QH13 Art. 27) while allowing pre-go-live cutover corrections.
