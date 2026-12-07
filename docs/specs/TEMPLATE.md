# `SPEC-<MODULE>-<NNN>`: `<Title>`

**Status:** `Draft` | **Module:** `<MODULE>` | **Phase:** `<P1..P9>` | **Spec Due:** `<DD/MM/YYYY>`

> Every section `1–9` is mandatory (`N/A — <reason>` allowed when genuinely inapplicable).

## 1. Scope, Non-Scope & Traceability
- **In Scope:** ...
- **Out of Scope:** ...
- **BRD & Legal Sources (`TRACEABILITY.csv`):** `BR-...` (`docs/brd/...`), statutes (`docs/brd/Official_text/...`), ADRs (`docs/adr/...`).

## 2. Domain Model & Invariants (Zero I/O)
- **Entities & Value Objects:** ... (`Decimal` only for money/rates).
- **Invariants (`INV-xx`):**
  - `INV-01` *(BR-...)*: ...

## 3. State Machines
| Entity | State | Trigger | Next State | Guard(s) | Allowed Role(s) | Audit Event |
|---|---|---|---|---|---|---|
| ... | ... | ... | ... | ... | ... | ... |

## 4. Data Model & Persistence
- **DB Placement:** `registry.db` vs. `{company_id}.db` (`company_id` retained on all client tables).
- **Tables / Columns / Types:** Money/FX columns = `TEXT` (`Decimal`); timestamps = UTC ISO-8601 (`TEXT`); constraints, indexes, triggers.
- **Migration Notes:** `migrations/{registry,client}/...` (`schema_version`, resumable).

## 5. Operations & API
| Op / Endpoint | Input | Validation Order | Error Mapping (`AccountingError` / `ApiError`) | Auth & SoD (`Role`, `Maker != Checker`) | Idempotency | Offline-Sync Behavior |
|---|---|---|---|---|---|---|
| ... | ... | ... | ... | ... | ... | ... |

## 6. Calculations & Worked Examples
- Formulas, rounding rules (`BR-NFR-020`: `VND` = 0 decimals), and numeric worked examples.

## 7. Test Plan (`TC-<MODULE>-nnn`)
| Test ID | Kind (`unit`/`prop`/`int`/`iso`/`sync`/`crash`) | Verifies (`BR` / `INV`) | Scenario & Expected Result |
|---|---|---|---|
| `TC-...-001` | ... | ... | ... |

## 8. NFR Impact
- Audit (`audit_logs` in same `BEGIN IMMEDIATE` tx), Security/PII (`NĐ 356/2025`), Performance budget, Backup/Restore (`restore_epoch`).

## 9. Open Questions & Acceptance Checklist
- **Open Questions:** Linked to `OWNER_DECISIONS.md` (`#1–#8`) or `BRD-READINESS.md` gaps.
- **Definition of Done ("Spec Approved" Gate):**
  - [ ] All referenced `BR-*` and `INV-*` covered in `TC-*`.
  - [ ] Blocking Owner Decisions & `[VERIFY]` items resolved or explicitly gated.
  - [ ] Reviewed & signed off (`Draft → Review → Approved`).
