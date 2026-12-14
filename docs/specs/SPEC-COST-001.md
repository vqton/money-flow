# SPEC-COST-001: Manufacturing & WIP Costing (`P5`)

**Status:** `Approved` | **Module:** `COST` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P5` | **BRD:** [11-module-cost.md](../brd/11-module-cost.md)

## 1. Scope
- **Cost Accumulation (`621`, `622`, `627` -> `154`):** `total_manufacturing_cost = direct_material_621 + direct_labor_622 + overhead_627`.
- **Finished Goods Transfer (`154` -> `155`):** `finished_cost = opening_wip + total_manufacturing_cost - closing_wip`.
