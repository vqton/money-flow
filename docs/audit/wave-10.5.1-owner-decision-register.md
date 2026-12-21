# Wave 10.5.1 — Owner Decision Register

**Status:** **APPROVED BY OWNER (2026-12-21)** — Legal baseline verified against Law 88/2015/QH13 (amended by Law 56/2024/QH15), Circular 99/2025/TT-BTC (effective 2026-01-01), Circular 133/2016/TT-BTC, and VAS 02.

---

## D-01 — Inventory Valuation Policies (7 Individual Decisions)

Source: [wave-10.3-inventory-policy-decisions.md](../waves/wave-10.3-inventory-policy-decisions.md)

| Sub-ID | Original Question | Current Behavior | Options | Recommended Default | Owner Decision |
|---|---|---|---|---|---|
| `D-01.1` | Moving vs. periodic weighted average? | `compute_issue_cost` uses formula helper only; no GL posting | Moving / Periodic (month-end) | Periodic (month-end) | **APPROVED: Periodic (month-end)** |
| `D-01.2` | Company-wide vs. warehouse-specific cost pool? | `inventory_balances` keyed per `(company_id, warehouse_id, item_id)` | Company-wide / Warehouse-specific | Company-wide per item | **APPROVED: Company-wide per item** |
| `D-01.3` | Backdated transaction recalculation? | Not implemented | Block / Auto-recalculate in open period | Auto-recalculate in open period | **APPROVED: Auto-recalculate in open period (strict block in closed period)** |
| `D-01.4` | Purchase freight & landed-cost allocation? | Not implemented | Expense immediately / Allocate by value | Allocate by value | **APPROVED: Allocate by value (VAS 02)** |
| `D-01.5` | Purchase return cost treatment? | Not implemented | Original receipt cost / Current avg | Original receipt cost | **APPROVED: Original receipt cost** |
| `D-01.6` | Negative stock exceptions? | `compute_issue_cost` blocks (`422 INSUFFICIENT_STOCK`) | Strict block / Controlled exception | Strict block | **APPROVED: Strict block** |
| `D-01.7` | Inter-warehouse transfer valuation? | Not implemented | Quantity-only / Cost-carrying | Quantity-only (if company-wide pool) | **APPROVED: Quantity-only (zero GL impact)** |

> **Impact:** `D-01` unblocks `DEF-10`, `DEF-17`, and Wave 10.9 valuation/COGS work (after Waves 10.6–10.8 complete).

---

## D-02 — P&L (`B 02-DN`) Account Mapping Scope

| Account | Classification (Circular 99/2025/TT-BTC; B 02-DN) | Current Support (`src/reporting/mod.rs:141-196`) | Status |
|---|---|---|---|
| `515` | Financial income (`Mã số 22` under TT 99) | Not queried | **APPROVED** |
| `521` | Revenue deductions (`Mã số 02`) | Not queried | **APPROVED** |
| `635` | Financial expenses (`Mã số 23`; borrowing `Mã số 24`) | Not queried | **APPROVED** |
| `711` | Other income (`Mã số 31`) | Not queried | **APPROVED** |
| `811` | Other expenses (`Mã số 32`) | Not queried | **APPROVED** |
| `821` | Corporate income tax expense (`Mã số 51` / `52`) | Not queried | **APPROVED** |

- **Implementation Note:** Circular 99/2025/TT-BTC inserts `Mã số 21` (Investment property P&L), shifting `515` (`22`), `635` (`23`), `641` (`25`), `642` (`26`), with Net Operating Profit `Mã số 30 = 20 + 21 + 22 - (23 + 25 + 26)`. Preserve regime-aware mapping (`TT99` vs `TT133`).
- **Owner Decision:** **APPROVED (2026-12-21)**

---

## D-03 — Customers vs. Suppliers UI (`PartnersPage.tsx`)

- **Current Behavior:** Backend separates `customers` and `suppliers` (`GET/POST /api/v1/treasury/{customers,suppliers}`); frontend `PartnersPage.tsx` calls unified `/api/v1/accounting/partners` (404).
- **Options:**
  1. **Split UI into separate Customers (`131`) & Suppliers (`331`) views** (Recommended — matches backend, Law 88/2015/QH13, and `GEMINI.md` §3).
  2. **Add unified `/partners` BFF wrapper** (Adds coupling, blurs statutory entities).
- **Owner Decision:** **APPROVED Option 1 — Split UI into separate Customers (`131`) & Suppliers (`331`) views (2026-12-21)**
