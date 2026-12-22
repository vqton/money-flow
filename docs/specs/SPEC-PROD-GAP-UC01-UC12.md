# SPEC-PROD-GAP-UC01-UC12: Vietnamese SME Production Accounting Logic Core

**Authority:** Law on Accounting 88/2015/QH13 (amended by Law 56/2024/QH15), Circular 99/2025/TT-BTC (effective 2026-01-01, Appendix II Chart of Accounts), VAS 01/02/14/15/21.  
**Market Usability Reference:** MISA AMIS, FAST Business (workflow ergonomics only; statutory law is sole authority).  
**Scope:** Resolves all 12 logic-core, business-rule, and process gaps (`UC-01`..`UC-12`) identified in the Wave 10.12 codebase audit.

---

## UC-01: Full Statutory Chart of Accounts (`TT99_2025` / `TT133_2016`)

- **BRD / Legal:** Circular 99/2025/TT-BTC Appendix II; businesses must record transactions on statutory accounts before opening/closing books.
- **Business Rules:**
  - `default_coa_seed()` must include all core SME accounts:
    - Assets (`1*`, `2*`): `1111`, `1112`, `1121`, `1122`, `131`, `1331`, `1332`, `1388`, `141`, `152`, `153`, `154`, `155`, `156`, `157`, `211`, `214` (contra-asset `CREDIT`), `242`.
    - Liabilities (`3*`): `331`, `3331`, `3334`, `3335`, `3338`, `334`, `3382`, `3383`, `3384`, `3386`, `3388`, `341`.
    - Equity (`4*`): `4111`, `4211`, `4212`.
    - Revenue/Income (`5*`, `7*`): `5111`, `515`, `521` (`DEBIT`), `711`.
    - Expenses (`6*`, `8*`): `621`, `622`, `623`, `627`, `632`, `635`, `641`, `642`, `811`, `821`.
    - Closing (`9*`): `911` (`CREDIT`).
  - Seeding is idempotent (`ON CONFLICT DO NOTHING`) so existing clients upgrade safely without overwriting custom accounts.
- **Workflow:** `POST /api/v1/accounting/accounts/seed` → insert missing accounts → return `{ seeded }`.
- **Happy Path:** New or existing client calls `/seed` → all missing statutory accounts inserted; `911`, `4211`, `4212`, `334`, `3334`, `211`, `214`, `154` become active.
- **Exception Paths:**
  - Custom deactivated account (`is_active = FALSE`) is NOT silently reactivated by `/seed`.
- **Tests:**
  - Unit: `default_coa_seed_has_core_accounts` asserts `911`, `4211`, `4212`, `3334`, `334`, `211`, `214`, `154`, `621..627`.
  - PG: Seed twice on same client → second run `seeded == 0`, zero errors.

---

## UC-02: Period-End P&L Closing (`5xx/6xx/7xx/8xx → 911 → 4212`) & Year-End (`4212 → 4211`)

- **BRD / Legal:** Circular 99/2025/TT-BTC; all `5*..8*` accounts must have zero ending balance after closing; net profit/loss transfers to `4212` (current year) and at fiscal year-end `4212 → 4211` (prior year).
- **Business Rules:**
  - Only runs in an **OPEN** period (`ensure_open_period`).
  - Compute net `debit - credit` per `5*..8*` account in `period_code` (`POSTED`/`REVERSED`).
  - Credit-balance income (`511*`, `515*`, `711*`): `Dr <acc> / Cr 911`.
  - Debit-balance deductions/expenses (`521*`, `632*`, `635*`, `641*`, `642*`, `811*`, `821*`): `Dr 911 / Cr <acc>`.
  - Net `911` balance (`total_income - total_expense`): if `> 0` → `Dr 911 / Cr 4212`; if `< 0` → `Dr 4212 / Cr 911`.
  - Posted as `correction_type = 'ADJUSTMENT'` (or `CLOSING`) with `audit_logs` (`CLOSING_ENTRIES`).
- **Workflow:** Open period → `POST /api/v1/accounting/periods/{period_code}/closing-entries` → lock period `FOR UPDATE` → compute `5*..8*` balances → post balanced voucher → commit.
- **Happy Path:** `5111` Cr 1,000,000, `632` Dr 600,000, `642` Dr 100,000 → posts `Dr 5111 1,000,000 / Cr 911 1,000,000`, `Dr 911 700,000 / Cr 632 600,000 / Cr 642 100,000`, `Dr 911 300,000 / Cr 4212 300,000`.
- **Exception Paths:**
  - Closed period → `422 PERIOD_CLOSED`.
  - Missing `911` or `4212` → `422 inactive or missing account_code`.
  - Re-run with unchanged inputs → `200 OK` (`replayed: true`), no duplicate voucher.
- **Tests:**
  - Unit: `closing_entries_profit_case`, `closing_entries_loss_case`, `closing_entries_sales_deduction_521`, `closing_entries_zero_balances_returns_empty`.
  - PG: Verify `5111/632/642/911` all net to `0`, `4212 == 300,000`, `B 01-DN` `is_balanced == true`, idempotent replay, closed-period `422`.

---

## UC-03: Controlled Period Reopening & Year-End Lock

- **BRD / Legal:** Law 88/2015/QH13; post-close adjustments require authorized reopening with mandatory reason and audit trail; finalized fiscal years cannot be reopened.
- **Business Rules:**
  - `POST /api/v1/accounting/periods/{period_code}/reopen` requires non-empty `reason`.
  - Blocked (`422 FISCAL_YEAR_CLOSED`) if fiscal year is finalized.
  - Reverses any auto-generated `911`/VAT closing vouchers via `FULL_REVERSAL` (preserving immutability).
  - Sets `is_closed = FALSE`, writes `REOPEN_PERIOD` + `reason` to `audit_logs`.
- **Happy Path:** Admin reopens `2026-01` with `"Late supplier invoice"` → closing voucher reversed, `is_closed = FALSE`, `audit_logs` recorded.
- **Exception Paths:** Empty reason (`422`), already open (`422 PERIOD_ALREADY_OPEN`), finalized fiscal year (`422 FISCAL_YEAR_CLOSED`).
- **Tests:** Unit + PG test verifying reopen reverses `911` voucher, allows new posting, and blocks reopening finalized year.

---

## UC-04 & UC-05: `B 01-DN` Balance Sheet & `B 02-DN` Income Statement Alignment

- **BRD / Legal:** Circular 99/2025/TT-BTC `B 01-DN` (Statement of Financial Position) & `B 02-DN` (Income Statement).
- **Business Rules:**
  - `B 01-DN`: For interim/open `as_of` dates where `5*..8*` are not yet closed to `4212`, include unclosed net P&L in Equity so `Assets == Liabilities + Equity`.
  - `B 02-DN`: Exclude `911` closing vouchers (e.g. `WHERE NOT EXISTS (SELECT 1 FROM voucher_lines c WHERE c.voucher_id = v.id AND c.account_code = '911')`) so `B 02-DN` reports gross period revenue/expense even after `911` closing.
- **Happy Path:** Period with revenue & expenses shows `B 02-DN` net profit == `300,000` AND `B 01-DN` `is_balanced == true` both before and after `911` closing.
- **Exception Paths:** Unbalanced GL voucher → `B 01-DN` `is_balanced == false`.
- **Tests:** PG test checking `B 01-DN` and `B 02-DN` before and after `POST /closing-entries`.

---

## UC-06: Standalone Receipt / Issue GL Integrity

- **BRD / Legal:** Law 88/2015/QH13; every inventory value mutation must be backed by a double-entry GL voucher (`156`).
- **Business Rules:** `post_goods_receipt` & `post_goods_issue` must either require `counterpart_account_code` and post an atomic GL voucher via `post_voucher_in_tx`, or be restricted to reconciliation-safe adjustments.
- **Happy Path:** Goods issue posts `Dr 632 / Cr 156` atomically with `inventory_movements`.
- **Exception Paths:** Missing/inactive counterpart account (`422`), insufficient stock (`422 INSUFFICIENT_STOCK`), closed period (`422 PERIOD_CLOSED`).
- **Tests:** PG test verifying `inventory_reconciliation` remains `is_reconciled == true` after standalone receipt/issue.

---

## UC-07: Sales Return (`521` / `3331` / `131` + `156` / `632`)

- **BRD / Legal:** Circular 99/2025/TT-BTC; returned goods reduce revenue via `521` (not direct debit to `511`), reduce output VAT `3331` and AR `131`, and restock inventory `Dr 156 / Cr 632` at original issue cost.
- **Business Rules:** Cumulative returned qty <= original sale qty (locked `FOR UPDATE` on original `ISSUE` movement, mirroring Wave 10.10.1 Purchase Return).
- **Happy Path:** Return 2 of 10 sold units → `Dr 521 / Dr 3331 / Cr 131` + `Dr 156 / Cr 632`, `inventory_balances` +2, `ar_ap_ledger` `DECREASE`.
- **Exception Paths:** Excess return qty (`422 RETURN_QTY_EXCEEDS_SALE`), closed period (`422 PERIOD_CLOSED`).
- **Tests:** Unit + PG concurrency test for cumulative sales return cap + GL/AR/Inventory reconciliation.

---

## UC-08: Multi-Line Purchase Invoice & Proportional Freight Allocation (VAS 02)

- **BRD / Legal:** VAS 02; purchase freight/landed cost must be allocated across items on the same invoice by purchase value.
- **Business Rules:** `alloc_i = (freight * line_val_i / total_goods_val).round_dp(4)`, with exact remainder on the last line (`sum(alloc_i) == freight`).
- **Happy Path:** 2 items (`1,000,000` and `2,000,000`) + freight `300,000` → allocated `100,000` and `200,000`.
- **Exception Paths:** Negative freight (`422`), zero total goods value (`422`).
- **Tests:** Unit test for rounding remainder conservation + PG test for multi-line purchase.

---

## UC-09: Period-End VAT Netting (`Dr 3331 / Cr 1331`)

- **BRD / Legal:** Circular 99/2025/TT-BTC; monthly/quarterly VAT deduction nets `min(output_3331, input_1331)` via `Dr 3331 / Cr 1331`.
- **Business Rules:** `net_deduct = min(credit_bal_3331, debit_bal_1331)`. If `> 0`, post `Dr 3331 / Cr 1331`.
- **Happy Path:** `1331` = 100,000, `3331` = 150,000 → posts `Dr 3331 100,000 / Cr 1331 100,000` (remaining `3331` payable = 50,000).
- **Exception Paths:** Zero balance on either account → no-op; closed period → `422 PERIOD_CLOSED`.
- **Tests:** Unit + PG test verifying `1331` & `3331` balances after netting.

---

## UC-10: Bank Account GL Derivation

- **BRD / Legal:** Treasury controls; cash/bank receipts and payments must map to a configured `bank_accounts.gl_account_code` (`112*`) or cash `1111`.
- **Business Rules:** Accept optional `bank_account_id`; when provided, look up `gl_account_code` from `bank_accounts WHERE company_id = $1 AND id = $2`.
- **Happy Path:** Receipt with `bank_account_id` posts to that bank's `1121` / `1122` account.
- **Exception Paths:** Unknown `bank_account_id` (`404`).
- **Tests:** PG test verifying `bank_account_id` routes to the configured `gl_account_code`.

---

## UC-11: AR/AP Invoice-Level Allocation & Aging

- **BRD / Legal:** Circular 99/2025/TT-BTC; partner balances must be traceable to open invoices and aged (`0-30`, `31-60`, `61-90`, `>90` days).
- **Business Rules:** Optional `source_voucher_id` on receipts/payments; aging computed from `posting_date` vs `as_of_date`.
- **Happy Path:** `GET /api/v1/treasury/ar-ap/aging?as_of=2026-03-31` returns bucketed balances matching `ar_ap_summary`.
- **Exception Paths:** Allocation exceeding invoice remaining balance (`422`).
- **Tests:** Unit bucket test + PG test verifying aging total == `ar_ap_summary`.

---

## UC-12: Construction Project Cost (`154` / `621..627`) GL Integration

- **BRD / Legal:** Circular 99/2025/TT-BTC; construction/service WIP costs must post to GL (`154` or `621..627`) atomically with `project_costs`.
- **Business Rules:** `record_project_cost` calls `post_voucher_in_tx` (`Dr 154/621..627 / Cr counterpart_account`) and stores `voucher_id` on `project_costs`.
- **Happy Path:** Record material cost `50,000,000` → `project_costs` row + `Dr 154 50,000,000 / Cr 331 50,000,000` voucher.
- **Exception Paths:** Closed period (`422 PERIOD_CLOSED`), invalid account (`422`).
- **Tests:** PG test verifying `project_costs` total == `GL 154` balance.

---

## UC-13: Live Client Dashboard KPIs (`111/112`, `131`, `331`, `156`)

- **BRD / Legal:** Circular 99/2025/TT-BTC; accountants need real-time GL control balances on workspace entry (no hardcoded `0 đ`).
- **Business Rules:**
  - `GET /api/v1/reports/dashboard-kpis?as_of=YYYY-MM-DD`:
    - `cash_and_bank`: `SUM(debit - credit)` for `111*` + `112*` (`POSTED`/`REVERSED`).
    - `ar_total`: `SUM(debit - credit)` for `131*`.
    - `ap_total`: `SUM(credit - debit)` for `331*`.
    - `inventory_total`: `SUM(debit - credit)` for `156*` (or `items.gl_inventory_account`).
- **Happy Path:** Client with posted sales/purchases/receipts sees exact `Decimal` balances on `Bàn làm việc`.
- **Exception Paths:** No active client (`400`/`403`), API error renders `Alert` (never silent `0 đ` fallback).
- **Tests:** PG integration test + Vitest DOM test for loading/success/error states.

---

## UC-14: Fiscal-Year Close (`4212 → 4211` & `is_year_closed`)

- **BRD / Legal:** Circular 99/2025/TT-BTC; at fiscal year-end, current-year retained earnings (`4212`) transfers to prior-year (`4211`), and all periods in that fiscal year are locked (`is_year_closed = TRUE`).
- **Business Rules:**
  - `POST /api/v1/accounting/fiscal-years/{year}/close`:
    - Requires all periods of `{year}` to be closed (`is_closed = TRUE`) and `911 → 4212` completed.
    - Posts `Dr 4212 / Cr 4211` (if profit) or `Dr 4211 / Cr 4212` (if loss) on `year-12-31` (or last period `end_date`).
    - Sets `is_year_closed = TRUE` on all periods in `{year}` + writes `CLOSE_FISCAL_YEAR` to `audit_logs`.
- **Happy Path:** Year `2026` closed → `4212 == 0`, `4211 == net_profit`, `reopen_period` returns `422 FISCAL_YEAR_CLOSED`.
- **Exception Paths:** Any period in `{year}` still open (`422`), already closed (`422`).
- **Tests:** PG test verifying `4212 → 4211` transfer + `reopen_period` blocked.

---

## UC-15: URL Routing & 4-Step Month-End Closing Wizard (Frontend)

- **BRD / Usability:** MISA AMIS / FAST Business standard; every workspace screen has a bookmarkable URL (`/vouchers`, `/sales`, `/period-close`), and `PeriodClosePage` guides the 4 statutory steps in order:
  1. `Tính giá xuất kho BQGQ` (`POST /trading/recalculate-cost`)
  2. `Khấu trừ thuế GTGT (3331 → 1331)` (`POST /periods/{code}/vat-netting`)
  3. `Kết chuyển lãi lỗ (911 → 4212)` (`POST /periods/{code}/closing-entries`)
  4. `Khóa sổ kỳ kế toán` (`POST /periods/{code}/close`)
- **Happy Path:** `F5` reload preserves current screen; accountant clicks Steps 1 → 2 → 3 → 4 in sequence and closes period.
- **Exception Paths:** Any step error shows Vietnamese statutory message; Step 4 disabled if `blocking_count > 0`.
- **Tests:** Vitest route-sync & 4-step wizard state tests + `/browser` E2E.
