# Wave 10.5 — Accounting Workflow & Business-Rule Gap Assessment

**Date:** 2026-12-21  
**Baseline:** `main` @ `ec2b4d1` (`origin/main` synced; protected local files `.gitignore`, `dev.ps1`, `frontend/tsconfig.tsbuildinfo` untouched)  
**Mode:** Assessment-only (no features implemented, no accounting policies invented, 7 inventory valuation decisions untouched, no commit/push).

> **Note:** `accounting-engineering-loop` skill is not present in `.agents/skills/`; this assessment follows `.specify/memory/constitution.md`, `AGENTS.md`, and `GEMINI.md`.

---

## 1. Executive Summary

While `src/` implements 42 real Actix Web routes and `frontend/` renders 39 screens with passing unit/build checks, **significant frontend-to-backend route/DTO mismatches and missing database/business-rule safeguards exist**:
- Only **8** endpoint groups in `frontend/src/api/client.ts` match `src/lib.rs` (auth, firm list/switch, periods list/close, and all 5 Wave 10.4.2 reporting routes).
- **17** calls in `client.ts` either 404 or send mismatched request/response DTOs.
- **0** DB immutability triggers, **missing FKs & CHECK constraints**, and **only 1 index** exist across `migrations/client/*.sql`.
- The **7 Inventory Valuation Policy decisions** (`docs/waves/wave-10.3-inventory-policy-decisions.md`) remain **OPEN** and untouched.

---

## 2. Frontend-to-Backend Route & DTO Matrix (`client.ts` vs `src/lib.rs`)

### Verified Matches (8)
- `authApi.me` → `GET /api/v1/auth/me`
- `authApi.login` → `POST /api/v1/auth/login`
- `authApi.logout` → `POST /api/v1/auth/logout`
- `firmApi.listClients` → `GET /api/v1/firm/clients`
- `firmApi.switchClient` → `POST /api/v1/firm/clients/{company_id}/switch`
- `setupApi.listPeriods` → `GET /api/v1/accounting/periods` *(UI DTO omits `start_date`/`end_date`)*
- `setupApi.togglePeriod(..., true)` → `POST /api/v1/accounting/periods/{period_code}/close`
- `reportingApi.*` → all 5 routes match exactly (`ar-ap/reconciliation`, `ar-ap/summary`, `vat-summary`, `income-statement`, `balance-sheet`)

### Critical & High Mismatches (17)
| Severity | Frontend (`client.ts`) | Real Backend (`src/lib.rs`) | Gap |
|---|---|---|---|
| **Critical** | `GET /api/v1/accounting/config` | `GET /api/v1/accounting/company` | 404 + DTO mismatch (`regime_code`, `fiscal_year_start_month`, `functional_currency`) |
| **Critical** | `PUT /api/v1/accounting/config` | *(none)* | 404 missing endpoint |
| **Critical** | `POST /api/v1/accounting/vouchers` | `POST /api/v1/accounting/vouchers` | **Always 400**: UI lacks `idempotency_key` & sends paired `debit_account`/`credit_account` instead of `{ account_code, debit, credit }[]` |
| **Critical** | `GET /api/v1/accounting/vouchers` | `GET /api/v1/accounting/vouchers` | DTO mismatch (`voucher_number`, `period_code`, `POSTED\|VOIDED` vs `voucher_no`, `total_amount`, `DRAFT\|POSTED\|REVERSED`) |
| **Critical** | `POST /api/v1/accounting/vouchers/{id}/reverse` | `POST /api/v1/accounting/vouchers/{id}/void` | 404 + body mismatch (backend requires `VoidVoucherRequest { reason }`) |
| **Critical** | `GET /api/v1/accounting/reports/trial-balance?period=...` | `GET /api/v1/accounting/gl/trial-balance` | 404 + ignores `?period` + DTO mismatch (`total_debit`/`total_credit` only) |
| **Critical** | `GET/POST /api/v1/accounting/partners` | `GET/POST /api/v1/treasury/{customers,suppliers}` | 404 + violates statutory separation (customers & suppliers must stay distinct) |
| **Critical** | `GET/POST /api/v1/accounting/items` | `GET/POST /api/v1/trading/items` | 404 + DTO mismatch (`sku`, `gl_inventory_account`) |
| **Critical** | `GET/POST /api/v1/accounting/warehouses` | `GET/POST /api/v1/trading/warehouses` | 404 + DTO mismatch |
| **High** | `POST /api/v1/firm/clients` | `POST /api/v1/firm/clients` | Drops `regime` & `industry` silently |
| **High** | `GET /api/v1/accounting/accounts` | `GET /api/v1/accounting/accounts` | DTO mismatch (`account_code`, `name_vi`, `normal_balance`, `is_active`) |
| **High** | `POST /api/v1/accounting/periods/{code}/reopen` | *(none)* | 404 missing endpoint |
| **High** | `POST /api/v1/accounting/opening-balances` | *(none)* | 404 missing endpoint |
| **High** | `/api/v1/accounting/cash` | *(none)* | 404 missing endpoints |
| **High** | `/api/v1/accounting/{purchases,sales}` | *(none)* | 404 missing endpoints |
| **High** | `/api/v1/accounting/inventory[/valuation]` | `POST /api/v1/trading/{receipts,issues}`, `GET /reconciliation` | 404 missing list/valuation endpoints |
| **Medium** | `GET /api/v1/accounting/uoms` | *(none)* | 404 missing endpoint & table |

---

## 3. Accounting Business-Rule Gaps (Prioritized)

### Critical
1. **Immutability triggers missing (`migrations/client/*.sql`)**: No `BEFORE UPDATE/DELETE` triggers on `audit_logs`, `vouchers`, or `voucher_lines`.
2. **`close_period` incomplete (`src/accounting_core/foundation.rs:326-354`)**: No transaction, no `audit_logs` write, no already-closed guard, and no P&L closing transfers (`911`/`421`).
3. **Trading does not post GL vouchers (`src/trading/mod.rs`)**: Receipts/issues mutate `inventory_balances` without GL postings (`156`/`632`/`331`).
4. **No HTTP endpoint writes to `ar_ap_ledger`**: Only raw SQL inserts in `tests/reporting_integration.rs` populate AR/AP subledger.

### High
5. **Lost-update race on first concurrent goods receipt (`src/trading/mod.rs:306-324`)**: `FOR UPDATE` locks nothing when no row exists; concurrent `ON CONFLICT DO UPDATE` overwrites instead of summing.
6. **Missing period-lock checks**: `post_goods_receipt`, `post_goods_issue`, and `industries::record_project_cost` do not verify the accounting period is open.
7. **`create_period` allows overlapping ranges (`src/accounting_core/foundation.rs:284-322`)**: Makes `LIMIT 1` period lookup ambiguous.
8. **`void_voucher` does not reverse subledgers (`src/accounting_core/vouchers.rs:286-296`)**: Linked `ar_ap_ledger` / `inventory_movements` rows are not reversed or excluded.
9. **`ar_ap_summary` orphan & voided-voucher gap (`src/treasury/mod.rs:382-414`)**: `LEFT JOIN` omits orphan `ar_ap_ledger` rows and includes `VOIDED` vouchers.
10. **`inventory_reconciliation` omits GL `156*` comparison (`src/trading/mod.rs:475-492`)**.
11. **Missing FKs & `CHECK` constraints (`migrations/client/*.sql`)**: `chart_of_accounts` PK lacks `company_id`; missing FKs on `account_code`, `period_code`, `voucher_id`, `warehouse_id`, `item_id`, `customer_id`, `linked_voucher_id`; zero `CHECK` constraints.

### Medium / Low
12. Concurrent duplicate `idempotency_key` returns `500` (`23505`) instead of replaying `200 OK` (`vouchers.rs:186`).
13. `SELECT COUNT(*)` voucher numbering (`vouchers.rs:163`) instead of dedicated counter table.
14. `Decimal` scale `>4` silently rounded by PostgreSQL `NUMERIC(18,4)`.
15. `compute_issue_cost` rounding dust on full issue (`trading/mod.rs:45-47`).
16. Only 1 index (`idx_documents_company_id`) across all 6 client migrations.
17. `income_statement` covers only `511*`, `632*`, `641*`, `642*` (omits `515*`, `521*`, `635*`, `711*`, `811*`, `821*`).
18. Missing `audit_logs` writes in `foundation`, `trading`, `treasury`, `industries`, `ops`.

---

## 4. Test Coverage Gaps (`tests/*.rs`)

- All 4 PG integration tests (`postgres_smoke`, `client_isolation`, `period_and_audit`, `reporting_integration`) are `#[ignore]`d by default.
- Missing live HTTP tests for: `post_voucher`, `void_voucher`, `trial_balance`, `foundation` (accounts/periods/close), `trading`, `treasury` CRUD, `industries`, `ops/documents`, cross-client *data* isolation (`Client A` voucher invisible to `Client B`), `PERIOD_CLOSED` (`422`), `CANNOT_VOID_IN_CLOSED_PERIOD` (`422`), `INSUFFICIENT_STOCK` (`422`), and concurrent races.

---

## 5. Evidence-Based Remediation Roadmap

1. **Wave 10.6 — Contract Alignment (Core GL, Setup & MDM):** Align `frontend/src/api/client.ts` & pages with real backend routes (`company`, `vouchers/void`, `gl/trial-balance`, separate `customers`/`suppliers`, `trading/{items,warehouses}`, `accounts`), plus `docs/api/openapi.yaml` & `schema.d.ts`.
2. **Wave 10.7 — DB Integrity & Period/Audit Hardening:** New client migration adding FKs, `CHECK` constraints, immutability triggers (`audit_logs`, `vouchers`, `voucher_lines`), indexes, overlap guard in `create_period`, transactional `close_period` with `audit_logs`, and `idempotency_key` replay handling.
3. **Wave 10.8 — Real Integration Tests:** HTTP/PG tests for `post_voucher`/`void_voucher`, `422 PERIOD_CLOSED`, cross-client *data* isolation, `ar_ap_summary` excluding `VOIDED`, and concurrent receipt race fix.
4. **Wave 10.9 — Owner-Approved Inventory & AR/AP Workflows:** After owner sign-off on the **7 Inventory Valuation Policy decisions**, implement trading-to-GL posting, `ar_ap_ledger` HTTP endpoints, aging, and `close_period` `911`/`421` closing transfers.

---

## 6. Unresolved Owner Decisions (STOP — Input Required)

1. **7 Inventory Valuation Policy decisions** (`docs/waves/wave-10.3-inventory-policy-decisions.md`): weighted-avg timing, cost pool scope, backdated tx recalculation, freight allocation, purchase returns, negative stock exceptions, inter-warehouse transfers.
2. **P&L Scope (`B 02-DN`):** Confirm whether financial/other income & expenses (`515`, `521`, `635`, `711`, `811`, `821`) are needed in Wave 10.6–10.7.
3. **Partners UI Separation:** Confirm splitting `PartnersPage.tsx` into separate **Customers** (`131`) & **Suppliers** (`331`) tabs/APIs per Law 88/2015/QH13 & existing backend design.
