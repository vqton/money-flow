# Wave 10.5.1 — Remediation Roadmap (Waves 10.6–10.9)

**Execution Order:** `10.6` (Contract Alignment) → `10.7` (DB/Period/Audit Hardening) → `10.8` (Real HTTP/PG Tests) → `10.9` (Trading-to-GL & AR/AP Workflows).  
**Status:** **READY FOR EXECUTION PLANNING** (`D-03`, `D-01`, and `D-02` all approved by owner on 2026-12-21).

---

## Wave 10.6 — API Contract Alignment
- **Objective:** Align `frontend/src/api/client.ts`, pages, `docs/api/openapi.yaml`, and `schema.d.ts` to authoritative backend routes (`company`, `vouchers/void`, `gl/trial-balance`, `treasury/{customers,suppliers}`, `trading/{items,warehouses}`, `accounts`).
- **Fixes:** `DEF-01`..`DEF-07`, `DEF-19` (contract portion).
- **Out of Scope:** New accounting postings, DB schema changes, `D-01` inventory valuation.
- **Owner Gate:** `D-03` (**APPROVED**: split UI into separate Customers `131` & Suppliers `331` views).
- **Exit Gate:** Zero 404/DTO mismatches on core Setup/MDM/GL routes; `npm test && npm run build` and `cargo test` pass; independent review 0 Critical/High.

## Wave 10.7 — Database Integrity & Period/Audit Hardening
- **Objective:** Add a new client migration (planned filename: `0007_integrity_hardening.sql`) for missing FKs, `CHECK` constraints, immutability triggers (`audit_logs`, `vouchers`, `voucher_lines`), and query indexes; harden `close_period` (tx + `audit_logs` + already-closed guard), `create_period` overlap guard, `trading`/`industries` period-lock checks, first-receipt atomic upsert (`ON CONFLICT DO UPDATE SET qty_on_hand = inventory_balances.qty_on_hand + EXCLUDED.qty_on_hand, total_value = inventory_balances.total_value + EXCLUDED.total_value`), and `idempotency_key` replay (`200 OK`).
- **Fixes:** `DEF-08`, `DEF-09` (non-closing-transfer part), `DEF-12`, `DEF-13`, `DEF-14`, `DEF-18`, `DEF-20`, `DEF-22` (a, b: audit writes & `Decimal` scale).
- **Out of Scope:** Automated `911`/`421` closing transfers or COGS posting (Wave 10.9).
- **Exit Gate:** Fresh migration + upgrade test pass; rollback verified; concurrency race fixed; independent review 0 Critical/High.

## Wave 10.8 — Real HTTP/PostgreSQL Integration Tests
- **Objective:** Close critical test coverage gaps with idempotent `#[ignore]`d PG integration tests exercising real Actix HTTP routes.
- **Fixes:** `DEF-23`.
- **Coverage Required:** `post_voucher` / `void_voucher`, `422 PERIOD_CLOSED` / `CANNOT_VOID_IN_CLOSED_PERIOD`, `422 INSUFFICIENT_STOCK`, cross-client *data* isolation (Client A voucher invisible to Client B), concurrent duplicate `idempotency_key`, concurrent first receipt.
- **Exit Gate:** All integration tests pass deterministically on repeated runs against local PostgreSQL 16+.

## Wave 10.9 — Trading-to-GL & AR/AP Workflows
- **Objective:** Implement GL posting integration for Trading receipts/issues, missing endpoints (`reopen`, `opening-balances`, `cash`, `purchases`, `sales`, `inventory` list/valuation, `uoms`), `ar_ap_ledger` HTTP endpoints + aging, `void_voucher` subledger reversal, `ar_ap_summary` orphan/`VOIDED` fix, `compute_issue_cost` full-issue rounding dust fix, GL `156*` reconciliation, `911`/`421` closing transfers, and `B 02-DN` extended accounts.
- **Fixes:** `DEF-09` (`911`/`421`), `DEF-10`, `DEF-11`, `DEF-15`, `DEF-16`, `DEF-17`, `DEF-19` (missing APIs), `DEF-21`, `DEF-22` (c, d: `uoms` & rounding dust).
- **Prerequisites:** Waves 10.6–10.8 complete + **`D-01` & `D-02` (APPROVED 2026-12-21)**.
- **Exit Gate:** Full Purchase/Sale → Subledger → GL → Reconciliation → Close cycle verified end-to-end; accountant sign-off.
