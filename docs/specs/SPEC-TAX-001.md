# SPEC-TAX-001: Statutory Tax (`VAT`, `CIT`, `READY_TO_SIGN` XML) (`P6`)

**Status:** `Approved` | **Module:** `TAX` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P6` | **BRD:** [10-module-tax.md](../brd/10-module-tax.md)

## 1. Scope
- **VAT Rate Schedule (`NQ 204/2025/QH15`, `Luật 48/2024`):** `8%` reduced rate before `2027-01-01`, `10%` standard rate from `2027-01-01` onward.
- **CIT Tiers:** `15%` (micro), `17%` (small), `20%` (standard) on taxable income.
- **XML Export:** `DRAFT -> READY_TO_SIGN -> FILED` with deterministic XML payload.
