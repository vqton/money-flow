# Specification Framework (`docs/specs/`)

## 1. Spec Lifecycle & Gate Rule
- **Lifecycle:** `Draft → Review → Approved → Implemented`.
- **Hard Gate:** **No module implementation code may start until its `SPEC-<MODULE>-nnn` is `Approved`.**
- **ID Convention:** `SPEC-<MODULE>-nnn` (e.g., `SPEC-FND-001`, `SPEC-GL-001`, `SPEC-SYNC-001`).

## 2. Test Mapping & Locations (`STRUCTURE.md` & `TESTING_STRATEGY.md`)
Every `SPEC-*` defines `TC-<MODULE>-nnn` cases mapped to `BR-*` and `INV-*`:
- `tests/unit/` (and inline `#[cfg(test)]`): pure domain invariants & arithmetic.
- `tests/accounting/`: `proptest` double-entry, rounding, closing, tax rules.
- `tests/integration/`: real SQLite file ACID, migrations, HTTP API (`Axum`).
- `tests/isolation/`: DB-per-client + `company_id` cross-tenant leak prevention.
- `tests/synchronization/`: Outbox/Inbox UUID idempotency, `restore_epoch`, `PERIOD_CLOSED`, crash recovery.

## 3. Key Index
- [TEMPLATE.md](TEMPLATE.md) — Mandatory 9-section spec template
- [BACKLOG.md](BACKLOG.md) — Ordered spec backlog aligned with `ROADMAP.md`
- [BRD-READINESS.md](BRD-READINESS.md) — BRD readiness review & gap counts
- [TRACEABILITY.csv](TRACEABILITY.csv) — 84-row `BR-*` traceability matrix
- [GLOSSARY.md](GLOSSARY.md) — Vietnamese statutory accounting & system glossary
