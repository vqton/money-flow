# SPEC-INV-001: Inventory Costing & NRV (`P5`)

**Status:** `Approved` | **Module:** `INV` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P5` | **BRD:** [07-module-inv.md](../brd/07-module-inv.md)

## 1. Scope
- **4 Costing Methods:** `FIFO`, `WeightedAveragePerpetual`, `WeightedAverageMonthly`, `SpecificIdentification`.
- **NRV Write-Down (`TT 48/2019` + `TT 24/2022`):** `provision = max(0, carrying_cost - nrv)` using `rust_decimal::Decimal`.
- **RBAC:** `JuniorDataEntry` drafts; `ClientAccountant` / `ChiefAccountant` posts; `ChiefAccountant` voids/adjusts NRV.
