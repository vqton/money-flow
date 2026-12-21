# Wave 10.5.1 — Verified Defect Register

**Baseline:** `D:\money-flow` | `main` @ `ec2b4d1`  
**Source Audit:** [wave-10.5-accounting-workflow-gap-assessment.md](wave-10.5-accounting-workflow-gap-assessment.md)  
**Mode:** Read-only reconciliation (zero code/schema changes).

| ID | Category | Severity | Module / Source Location | Status | Finding & Impact | Related Decision / Wave |
|---|---|---|---|---|---|---|
| `DEF-01` | Contract Mismatch | Critical | `frontend/src/api/client.ts:143-150` vs `src/accounting_core/vouchers.rs:37-46` | VERIFIED | `POST /api/v1/accounting/vouchers` lacks `idempotency_key` and sends paired dr/cr instead of `{ account_code, debit, credit }[]` (always 400). | Wave 10.6 |
| `DEF-02` | Contract Mismatch | Critical | `client.ts:142` vs `vouchers.rs:50-63` | VERIFIED | `GET /api/v1/accounting/vouchers` DTO shape & status enum mismatch (`POSTED\|VOIDED` vs `DRAFT\|POSTED\|REVERSED`). | Wave 10.6 |
| `DEF-03` | Contract Mismatch | Critical | `client.ts:151-152` vs `src/lib.rs:50`, `vouchers.rs:231-234` | VERIFIED | `/reverse` (no body) vs `/void` (requires `{ reason }`). | Wave 10.6 |
| `DEF-04` | Contract Mismatch | Critical | `client.ts:153-156` vs `src/lib.rs:52`, `vouchers.rs:355-362` | VERIFIED | `/reports/trial-balance?period=...` vs `/gl/trial-balance` (ignores `?period`, returns totals only). | Wave 10.6 |
| `DEF-05` | Contract Mismatch | Critical | `client.ts:99-104` vs `src/lib.rs:42` | VERIFIED | `GET/PUT /accounting/config` vs `GET /accounting/company` (no `PUT`, different fields). | Wave 10.6 |
| `DEF-06` | Contract Mismatch | Critical | `client.ts:119-124` vs `src/lib.rs:53-56` | VERIFIED | UI `/accounting/partners` merges customers & suppliers; backend separates `/treasury/{customers,suppliers}`. | `D-03`, Wave 10.6 |
| `DEF-07` | Contract Mismatch | Critical | `client.ts:125-136` vs `src/lib.rs:61-64` | VERIFIED | UI `/accounting/{items,warehouses}` vs `/trading/{items,warehouses}` (`sku`/`gl_inventory_account` mismatch). | Wave 10.6 |
| `DEF-08` | Missing Control | Critical | `migrations/client/*.sql` | VERIFIED | Zero `BEFORE UPDATE/DELETE` immutability triggers on `audit_logs`, `vouchers`, `voucher_lines`. | Wave 10.7 |
| `DEF-09` | Implementation Defect | Critical | `src/accounting_core/foundation.rs:326-354` | VERIFIED | `close_period` lacks tx, `audit_logs` write, already-closed guard, and `911`/`421` closing transfers. | Wave 10.7 / 10.9 |
| `DEF-10` | Missing Functionality | Critical | `src/trading/mod.rs` | VERIFIED | `post_goods_receipt` / `post_goods_issue` do not post GL vouchers (`156`/`632`/`331`). | `D-01`, Wave 10.9 |
| `DEF-11` | Missing Functionality | Critical | `src/treasury/mod.rs` | VERIFIED | No HTTP endpoint writes to `ar_ap_ledger`. | Wave 10.9 |
| `DEF-12` | Concurrency Defect | High | `src/trading/mod.rs:306-324` | VERIFIED | First concurrent goods receipt: `FOR UPDATE` locks nothing when absent; `ON CONFLICT DO UPDATE` overwrites instead of summing. | Wave 10.7 |
| `DEF-13` | Missing Control | High | `src/trading/mod.rs:256-471`, `src/industries/mod.rs:139-188` | VERIFIED | Receipts, issues, and project costs skip period-lock validation. | Wave 10.7 |
| `DEF-14` | Implementation Defect | High | `src/accounting_core/foundation.rs:284-322` | VERIFIED | `create_period` does not prevent overlapping `start_date..=end_date` ranges. | Wave 10.7 |
| `DEF-15` | Implementation Defect | High | `src/accounting_core/vouchers.rs:286-296` | VERIFIED | `void_voucher` does not reverse linked `ar_ap_ledger` or `inventory_movements`. | Wave 10.9 |
| `DEF-16` | Implementation Defect | High | `src/treasury/mod.rs:382-414` | VERIFIED | `ar_ap_summary` `LEFT JOIN` hides orphan `ar_ap_ledger` rows and includes `VOIDED` vouchers. | Wave 10.9 |
| `DEF-17` | Missing Functionality | High | `src/trading/mod.rs:475-492` | VERIFIED | `inventory_reconciliation` returns subledger value only; omits GL `156*` comparison. | `D-01`, Wave 10.9 |
| `DEF-18` | DB Integrity | High | `migrations/client/*.sql` | VERIFIED | Missing FKs (`account_code`, `period_code`, `voucher_id`, `warehouse_id`, `item_id`, `customer_id`, `linked_voucher_id`), `chart_of_accounts` PK lacks `company_id`, zero `CHECK` constraints, only 1 index. | Wave 10.7 |
| `DEF-19` | Contract / Missing API | High | `client.ts:66-70,106-115,159-180` | VERIFIED | `registerClient` drops `regime`/`industry`; `setupApi.listPeriods` UI DTO omits `start_date`/`end_date`; missing `reopen`, `opening-balances`, `cash`, `purchases`, `sales`, `inventory` list/valuation routes; `accounts` DTO mismatch. | Wave 10.6 (contract) / Wave 10.9 (missing APIs) |
| `DEF-20` | Concurrency / Error | Medium | `src/accounting_core/vouchers.rs:163,186` | VERIFIED | Concurrent duplicate `idempotency_key` returns 500 (`23505`) instead of replay; `SELECT COUNT(*)` numbering lacks counter table. | Wave 10.7 |
| `DEF-21` | Accounting Scope | Medium | `src/reporting/mod.rs:141-196` | VERIFIED (`D-02` APPROVED) | `income_statement` covers `511*`/`632*`/`641*`/`642*` only; omits `515*`/`521*`/`635*`/`711*`/`811*`/`821*`. | `D-02`, Wave 10.9 |
| `DEF-22` | Audit / Scale / Rounding / UOM | Medium | `foundation`, `trading`, `treasury`, `industries`, `ops`, `client.ts:137-138` | VERIFIED | **(a)** Missing `audit_logs` writes outside `vouchers.rs`; **(b)** `Decimal` scale `>4` silently rounded; **(c)** missing `uoms` endpoint/table; **(d)** `compute_issue_cost` rounding dust on full issue. | (a)(b) Wave 10.7; (c)(d) Wave 10.9 |
| `DEF-23` | Test Coverage | High | `tests/*.rs` | VERIFIED | All 4 PG tests `#[ignore]`d; missing live HTTP tests for `post_voucher`/`void_voucher`, `422 PERIOD_CLOSED`, cross-client data isolation, and concurrency races. | Wave 10.8 |
