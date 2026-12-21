# Wave 10.3 — Inventory Valuation Policy Decisions (Owner Approved 2026-12-21)

| # | Policy Decision | Options | Recommended Default | Accounting & Operational Impact |
|---|---|---|---|---|
| 1 | Weighted-average timing | Moving weighted average vs. Periodic (end-of-month) weighted average | **Periodic weighted average** (month-end) | Matches Circular 99/2025/TT-BTC SME practice; avoids backdated recalculation churn during daily entry. |
| 2 | Costing pool scope | Company-wide vs. Warehouse-specific | **Company-wide** per item | Simpler for trading SMEs; inter-warehouse transfers do not distort unit cost. |
| 3 | Backdated transactions | Block if later issues exist vs. Auto-recalculate | **Auto-recalculate** on periodic run (within open period) | Preserves chronological accuracy while respecting closed-period lock (`422 PERIOD_CLOSED`). |
| 4 | Purchase freight & landed cost | Expense immediately vs. Allocate to inventory cost | **Allocate by value** (optional line/allocation) | Required when freight is material to COGS. |
| 5 | Purchase returns | Return at original receipt cost vs. Current weighted avg | **Original receipt cost** (linked to receipt) | Prevents artificial inventory value drift. |
| 6 | Negative stock | Strict block vs. Allow with warning | **Strict block** (`negative_stock_is_blocked`) | Prevents undefined unit cost on goods issue. |
| 7 | Inter-warehouse transfers | Quantity-only move vs. Cost-carrying move | **Quantity-only** (under company-wide pool) | Zero GL impact; preserves total inventory value. |

> **Owner Approval (2026-12-21):** All 7 recommended defaults above (`1`–`7`) **APPROVED** for Wave 10.9 implementation (see [wave-10.5.1-owner-decision-register.md](../audit/wave-10.5.1-owner-decision-register.md)).
