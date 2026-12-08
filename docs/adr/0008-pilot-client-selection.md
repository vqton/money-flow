# ADR-0008: Pilot Client Selection & Cutover Readiness (`01/07/2027`)

**Date:** `2026-12-07`  
**Status:** Accepted (`2026-12-07`, Approved by Vincent — 4 pilot slots offline by `01/04/2027`, hard `0 VND` tie-out gate)  
**Owner:** Vincent  
**Blocked Module(s):** `MIG` (`15-module-mig.md`)

## Context
- Go-live is locked at **`01/07/2027`** (`docs/brd/open-items.md` §1.1, [ADR-0004](0004-clean-restart.md)).
- `docs/brd/15-module-mig.md` §8 requires selecting **3–5 pilot client companies** for a 1–2 month **Parallel Run** prior to `01/07/2027`, covering both **TT 99/2025/TT-BTC** and **TT 133/2016/TT-BTC** regimes as well as **Trading** and **Services** industries.
- No real client names may be committed to the repository (`AGENTS.md` §5 — synthetic data only).

## Decision (Provisional Framework)
1. **Anonymized Selection Framework:** Establish [PILOT_SELECTION.md](../pilot/PILOT_SELECTION.md) defining:
   - Weighted scoring criteria (Regime & Industry coverage, data cleanliness, transaction volume, client sponsor readiness, VAT/payroll complexity).
   - Mandatory **Regime × Industry matrix coverage** (minimum 1 `TT 99/2025` + 1 `TT 133/2016`; minimum 1 `Trading/INV` + 1 `Services/COST`).
   - Backward milestone schedule from **`01/07/2027`** (selection lock `< 01/05/2027`, opening balance & legacy-COA mapping to `TT 99`/`TT 133` `05/2027` (no TT 200 conversion, `ASM-MIG-001`), parallel run `05–06/2027`, go/no-go gate `25/06/2027`).
   - Hard **Go/No-Go criteria** (`0 VND` trial-balance & subledger tie-out, zero P0/S1 defects, 100% `audit_logs` completeness, UAT sign-off).
2. **Confidentiality:** Vincent records actual client-code mappings offline/securely; only anonymized slot IDs (`PILOT-01`..`PILOT-05`) are tracked in project docs.

## Consequences
- **Positive:** Gives `MIG` deterministic test targets and prevents late-June cutover surprises while complying with `AGENTS.md` §5 confidentiality rules.
- **Negative / Risk:** Delaying pilot selection past `01/05/2027` compresses the 1–2 month parallel run window before `01/07/2027`.
