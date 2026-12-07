# ADR-0002: BRD ID Scheme & Audit Handling (`D0`–`D4`)

**Approved by:** Vincent  
**Date:** `30/11/2026` (migrated from `docs/decisions.md` on `2026-12-07`)  
**Status:** Accepted

## Context
External references to `D-14` and `REQ-*` / `OP-*` / `E-*` IDs caused ambiguity against the repository's `BR-<MODULE>-NNN` ID scheme.

## Decision
1. **D0 (Repo Facts):** `id-map.csv` is void; `REQ-*` / `E-*` never existed in git history.
2. **D1 (`FA` Prefix):** Keep `BR-FA-001..004` for Fixed Assets.
3. **D2 (`MIG` Prefix):** Keep `BR-MIG-001..005` for Migration; do not rename any `BR-<MODULE>-NNN` ID.
4. **D3 (`REQ` / `OP` / `E`):** `REQ = BR-*`; assign `OP-001..011` to `docs/brd/open-items.md` items; do not create `E-*` IDs.
5. **D4 (Range Expansion):** Expand range shorthands (e.g., `BR-COMP-005..008`) into explicit ID lists in audit/status tables.

## Consequences
- Preserves requirement traceability across all BRD modules (`01-legal-matrix.md` – `15-module-mig.md`).
