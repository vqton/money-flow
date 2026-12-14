# SPEC-EINV-001: E-Invoice Online-Only Issuance (`NĐ 254/2026`, `TT 91/2026`) (`P8`)

**Status:** `Approved` | **Module:** `EINV` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P8`

## 1. Scope
- **Online-Only Guard (`INV-EINV-01`):** Official e-invoice issuance requires active online server connection; offline issuance is strictly rejected.
- **State Machine:** `DRAFT -> ISSUED -> ADJUSTED | CANCELLED` (non-destructive; no physical delete).
- **Idempotency:** Unique `(company_id, idempotency_key)` prevents duplicate issuance on retry.
- **RBAC:** `JuniorDataEntry` cannot issue or cancel; `ClientAccountant` / `ChiefAccountant` can issue; `ChiefAccountant` required for `CANCELLED`.
