# SPEC-PRAC-001: Practice Management, AML & Offboarding (`P7`)

**Status:** `Approved` | **Module:** `PRACTICE` (`domain` / `app` / `store-sqlite` / `api`) | **Phase:** `P7` | **BRD:** [13-module-practice.md](../brd/13-module-practice.md)

## 1. Scope
- **Work Queue:** Task status (`OPEN -> IN_PROGRESS -> DONE`).
- **AML (`NĐ 132/2026 Đ35a`):** Explicit `aml_flagged` boolean + audit trail.
- **Offboarding:** `ACTIVE -> OFFBOARDING -> OFFBOARDED` (cannot skip `OFFBOARDING`).
