# Business Requirements Document (BRD): Opening Balance & Subledger Cutover Core

**Feature:** `019-opening-balances-subledger-core`  
**Author Role:** Principal CFO (Vietnamese Statutory & ERP Cutover)  
**Legal Basis:** Law 88/2015/QH13, Circular 99/2025/TT-BTC, Circular 133/2016/TT-BTC, `docs/brd/15-module-mig.md` (`BR-MIG-002`)

---

## 1. Executive CFO Principle: "Zero Subledger Drift from Day 1"

In Vietnamese ERP cutovers (migrating from MISA AMIS, Fast Business, Bravo, or Excel), posting `131`, `331`, or `151`–`158` as naked General Ledger lines breaks operational accounting immediately:
- **AR/AP Aging & Open Invoices** return `0` even though `131`/`331` has balances on the Balance Sheet (`B 01-DN` / `B01a-DNN`).
- **Inventory Weighted-Average Costing & Trading Reconciliation** fail (`GL 156 != Inventory Subledger`).
- **Comparative `B 01-DN` / `F01-DNN` (`Số đầu năm`)** is wrong if cutover occurs mid-year (`01/07/YYYY`) without start-of-year comparative balances.

**Non-Negotiable CFO Invariant:**  
$$\text{GL Control Account Balance} \equiv \sum \text{Subledger Opening Items} \quad (\text{Difference} = 0)$$

---

## 2. Standard CFO Cutover Process (4-Step Sequence)

```mermaid
flowchart LR
  S1["Step 1: Master Data & Cutover Date\n(COA · Partners · Items · Warehouses · Open Period)"]
  S2["Step 2: Subledger Openings\n(AR/AP 131/331 by Partner · Inventory 15x by SKU/Warehouse)"]
  S3["Step 3: Non-Control GL Openings\n(111, 112, 133, 211, 214, 333, 341, 411, 421)"]
  S4["Step 4: Atomic Tie-Out & Post\n(SUM Dr == SUM Cr > 0 + Subledger Seed + Audit Log)"]
  S1 --> S2 --> S3 --> S4
```

### Step 1: Cutover Period & Comparative Date Scope
- Cutover `posting_date` must fall in an **open** accounting period (`accounting_periods.is_closed = FALSE`).
- If `posting_date` equals `fiscal_year_start` (e.g., `2026-01-01`), **Opening Period == Opening Fiscal Year**.
- If mid-year cutover (e.g., `2026-07-01`), optional `opening_year_rows` allow recording `01/01/YYYY` comparative figures for `B 01-DN` (`Số đầu năm`) without altering live `posting_date` subledgers.

### Step 2: Subledger Opening Inputs (Auto-Rollup to GL Control Accounts)
1. **AR / AP Opening Items (`131` Customers, `331` Suppliers):**
   - Attributes: `partner_type` (`CUSTOMER` | `SUPPLIER`), `partner_id`, `account_code` (`131*` or `331*`), `reference_no` (invoice/ref), `original_date`, `due_date?`, `currency_code` (`VND` default or FX), `exchange_rate`, `debit` (`>= 0`), `credit` (`>= 0`, mutually exclusive).
   - Effect: Creates `ar_ap_open_items` (so `list_open_invoices`, `apply_allocations`, and `ar_ap_aging` work immediately) AND aggregates `SUM(debit)` / `SUM(credit)` per `account_code` into the `OPENING_BALANCES` GL voucher.
2. **Inventory Opening Stock (`151`, `152`, `153`, `155`, `156`, `158`):**
   - Attributes: `warehouse_id`, `item_id`, `account_code` (matches `item.gl_inventory_account` or `1561`), `qty_on_hand >= 0`, `total_value >= 0`.
   - Effect: Seeds `inventory_balances` (`qty_on_hand`, `total_value`) + `inventory_movements` (`movement_type = 'OPENING'`) AND aggregates `SUM(total_value)` as `debit` per `account_code` into the `OPENING_BALANCES` GL voucher.

### Step 3: Non-Control GL Opening Rows
- Accounts such as `111*`, `112*`, `133*`, `211*`, `214*`, `242*`, `333*`, `334*`, `338*`, `341*`, `411*`, `421*`.
- **Control Account Guard:** Direct GL rows on `131*`, `331*`, and inventory accounts (`151`–`153`, `155`–`158`) MUST be rejected (`422 CONTROL_ACCOUNT_REQUIRES_SUBLEDGER`) unless derived from Step 2 subledger inputs. *(Optional `allow_unlinked_control_accounts` flag is prohibited in production cutover.)*

### Step 4: Equilibrium, Idempotency & Replacement Guard
- **Double-Entry Equilibrium:** $\sum \text{Debits} == \sum \text{Credits} > 0$ across combined GL + rolled-up subledger lines.
- **Idempotency:** Duplicate submission with identical `idempotency_key` + payload replays `200 OK`; different payload with same key returns `409 Conflict`.
- **Non-Destructive Replacement:** If an `OPENING_BALANCES` voucher already exists and subsequent operational vouchers/allocations/movements have been posted, reject replacement (`422`); if no downstream activity exists in an open period, atomically reverse (`FULL_REVERSAL`) the prior opening voucher + subledger openings before posting the new cutover.

---

## 3. Acceptance Criteria (CFO Sign-Off)
1. Trial Balance (`F01-DNN` / `CĐTK`) matches `SUM(Dr) == SUM(Cr)` at cutover.
2. `AR/AP Reconciliation` (`131`, `331` GL vs Partner Subledger) reports `difference == 0`.
3. `Trading Reconciliation` (`156` GL vs Inventory Subledger) reports `difference == 0`.
4. Subsequent customer receipt / supplier payment allocates cleanly against opening AR/AP items (`131`/`331`).
5. Subsequent sales / periodic weighted-average costing uses opening stock (`qty_on_hand`, `total_value`) accurately.
