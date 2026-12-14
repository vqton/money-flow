# Implementation Roadmap (`money-flow` Hybrid Architecture)

**Baseline:** Clean restart from BRD (`docs/brd/`), Hybrid Architecture ([ADR-0009](adr/0009-hybrid-architecture.md)), Target Workspace ([STRUCTURE.md](architecture/STRUCTURE.md)).  
**Fixed Gates:** Phase 1 fix `15/01/2027` | Phase 2 `01/03/2027` | Pilot lock `< 01/05/2027` (target `01/04/2027`) | Parallel Run `11/05/2027 – 25/06/2027` | **Go-Live `01/07/2027`**.  
**Spec Gate ([specs/README.md](specs/README.md)):** No module implementation code starts before its `SPEC-*` is `Approved` (due 1 week before phase start; see [specs/BACKLOG.md](specs/BACKLOG.md)).

---

## 1. Phase Schedule (Backward-Scheduled from `01/07/2027`)

| Phase | Scope & Modules | Spec Gate (`Due Date`) | Proposed Dates | Dependencies | Blocking Owner Decision(s) | Status |
|---|---|---|---|---|---|---|
| **P0** | **Architecture POC (`POC-00..POC-19`)** (`rusqlite` vs SQLx, 20-user WAL, sync, crash, FD limits, encryption) | [POC-PLAN.md](architecture/POC-PLAN.md) | `08/12/2026 – 04/01/2027` | Clean repo | `#5` (Cross-platform), `#6` (7d), `#7` (Backend/API first), `#8` (Optimistic `CONFLICT`) | **Done (Go; `POC-10` deferred to `frontend/`)** |
| **P1** | **Platform Foundation:** Argon2id + sessions (`registry.db`), DB-per-client actor (`BEGIN IMMEDIATE`), fleet migrator, RBAC/SoD, `PRACTICE` core | `SPEC-FND-001..004` (`29/12/2026`) | `05/01/2027 – 22/01/2027` | `P0` Go | `#1` (`< 15/01/2027`) | **Core Implemented** |
| **P2** | **Accounting Core Foundation:** Fiscal year, `TT 99/2025` & `TT 133/2016` COA, Art. 11.2 policy doc, periods, opening balances | [SPEC-GL-001](specs/SPEC-GL-001.md) (`16/01/2027`) | `23/01/2027 – 05/02/2027` | `P1` | `#2` Functional currency (`< 15/01/2027`) | **Core Implemented** |
| **P3** | **Module `GL` + Immutable `audit_logs` + Gapless Voucher Numbering** | [SPEC-GL-001](specs/SPEC-GL-001.md) (`16/01/2027`) | `06/02/2027 – 19/02/2027` | `P2` | `#1` SoD (`< 15/01/2027`) | **Core Implemented** |
| **P4** | **Modules `CASH` / `bank` / `AP` / `AR` (core):** `≥ 5M` non-cash, `30% EBITDA`, 3-way match, `NĐ 254 Đ9.2` | `SPEC-CASH/AP/AR-001` (`13/02/2027`) | `20/02/2027 – 14/03/2027` | `P3` | `#3` Tax-Agent (`< 01/03/2027`) | **Core Implemented** |
| **P5** | **Modules `INV` / `FA` / `COST`:** 4 costing methods, NRV (`TT 48/2019` + `TT 24/2022`), `TT 45/2013` + `1.6B` car cap, `154`/`621..627` | `SPEC-INV/FA/COST-001` (`08/03/2027`) | `15/03/2027 – 04/04/2027` | `P4` | — | **Core Implemented** |
| **P6** | **Modules `TAX` / `PAY` (Parallel Statutory Track):** VAT `8%→10%`, CIT `15/17/20%`, `READY_TO_SIGN` XML, BHXH `41/2024` + PIT `109/2025` | `SPEC-TAX/PAY-001` (`29/03/2027`) | `05/04/2027 – 28/04/2027` | `P4` (parallel w/ `P5` tail) | `#3` (`< 01/03/2027`) | **Core Implemented** |
| **P7** | **Module `CLOSE` + `PRACTICE` Completion:** 4-step close, `B 01-DN`..`B 09-DN` (90-day), work queue, AML (`NĐ 132/2026 Đ35a`), offboarding | `SPEC-CLOSE/PRAC-001` (`22/04/2027`) | `29/04/2027 – 14/05/2027` | `P5`, `P6` | — | **Core Implemented** |
| **P8** | **E-Invoice (Online-Only) + Full Offline Sync:** `NĐ 254/2026`, `TT 91/2026`, Outbox/Inbox, `restore_epoch`, encrypted drafts | `SPEC-EINV/SYNC-001` (`08/05/2027`) | `15/05/2027 – 31/05/2027` | `P1`, `P4` | `#6` (`< POC-05`), `#8` (`< POC-07`), `#7` (`< P1`) | **Core Implemented** |
| **P9** | **Module `MIG`, Hardening, Backup/Restore Drill & Parallel Run / UAT:** mid-year cutover (opening balances `30/06/2027`, `ASM-MIG-001`), `NĐ 356/2025` & `Luật 116/2025`, `0 VND` tie-out | `SPEC-MIG-001` (`24/04/2027`) | `01/05/2027 – 25/06/2027` (Go-Live `01/07/2027`) | `P6`, `P7`, `P8` | `#4` Pilot roster (`< 01/05/2027`, target `01/04`) | **Core Implemented (UAT Pending)** |

---

## 2. Statutory Deadlines Identified in `docs/brd/`

- **`01/01/2027`:** VAT `8% → 10%` transition (`NQ 204/2025/QH15`, `Luật 48/2024 Đ9.3`, `NQ 353/NQ-CP`) and paper receipt cutoff (`NĐ 254/2026 Đ44.2`).
- **Monthly / Quarterly Tax Filings:** VAT/PIT returns due 20th of following month (monthly) or last day of first month of following quarter (quarterly); KHBS within `05 years`, `0.03%/day` late interest (`Luật 108/2025/QH15`).
- **Insurance (`BHXH` / `BHYT` / `BHTN`):** Monthly contribution deadline = last day of following month; `0.03%/day` late/evasion (`Luật BHXH 41/2024 Đ34.4, Đ40–41`, `NĐ 283/2026 Đ43–44`).
- **Annual Financial Statements:** Due within **`90 days`** of fiscal year-end (`Luật Kế toán 88/2015 Đ29.3`).
- **PDP Subject Request SLA:** `02 working days` response / `15 days` fulfillment (`NĐ 356/2025 Đ5`).

---

## 3. Schedule Risk Assessment (No Optimism Bias)

> [!WARNING]
> **Critical Schedule Risk:** Total calendar time from `08/12/2026` to `01/07/2027` is **~29 weeks** (including Tết Nguyên Đán 2027 in Feb 2027). Building 13 statutory modules + hybrid offline sync + 6-week parallel run in 29 weeks leaves **zero buffer** if any phase slips.

- **Do NOT Back-Load `PRACTICE`, `MIG`, `TAX`, or `PAY`:** `PRACTICE` core starts in `P1`, `TAX`/`PAY` start immediately after `P4` (parallel with `P5`), and `MIG` pilot prep starts `01/05/2027` alongside `P7`/`P8`.
- **Fallback if `P0` or `P4–P6` Slips:** Protect the `11/05/2027 – 25/06/2027` parallel run and `01/07/2027` go-live by deferring non-critical Phase 1 scope (e.g. `COST` budgeting or Tauri 2 desktop wrapper) rather than compressing UAT or skipping `0 VND` tie-out.
