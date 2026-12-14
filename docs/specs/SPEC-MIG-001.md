# SPEC-MIG-001: Mid-Year Cutover & Opening Balance Tie-Out (`P9`)

**Status:** `Approved` | **Module:** `MIG` (`domain` / `app` / `store-sqlite` / `apps/tools`) | **Phase:** `P9` | **BRD:** [15-module-mig.md](../brd/15-module-mig.md)

## 1. Scope
- **Opening Balance Cutover (`ASM-MIG-001`, `30/06/2027`):** Import trial balance opening balances into `money-flow`.
- **`0 VND` Tie-Out Invariant (`INV-MIG-01`):** `sum(opening_debit) == sum(opening_credit)` with `0 VND` difference; any non-zero imbalance is rejected.
- **Backup/Restore Drill:** `VACUUM INTO` + `PRAGMA integrity_check = ok` + `restore_epoch` bump (verified in `apps/tools` & `store-sqlite`).
