# Implementation Roadmap (`money-flow` Hybrid Architecture)

**Baseline:** Clean restart from BRD (`docs/brd/`), Hybrid Architecture ([ADR-0005](adr/0005-hybrid-architecture.md)), Target Workspace ([STRUCTURE.md](architecture/STRUCTURE.md)).  
**Fixed Gates:** Phase 1 fix `15/01/2027` | Phase 2 `01/03/2027` | Pilot lock `< 01/05/2027` (target `01/04/2027`) | Parallel Run `11/05/2027 – 25/06/2027` | **Go-Live `01/07/2027`**.

---

## 1. Phase Schedule (Backward-Scheduled from `01/07/2027`)

| Phase | Scope & Modules | BRD Source | Proposed Dates | Dependencies | Blocking Owner Decision(s) | Status |
|---|---|---|---|---|---|---|
| **P0** | **Architecture POC (`POC-00..POC-19`)** (`rusqlite` vs SQLx, 20-user WAL, sync, crash, FD limits, encryption) | [POC-PLAN.md](architecture/POC-PLAN.md), [ADR-0005](adr/0005-hybrid-architecture.md) | `08/12/2026 – 04/01/2027` | Clean repo | `#5` (OS), `#6` (Max offline), `#7` (PWA vs Tauri), `#8` (Multi-offline) | **Next** |
| **P1** | **Platform Foundation:** Argon2id + sessions (`registry.db`), DB-per-client connection manager, single-writer actor (`BEGIN IMMEDIATE`), fleet migrator, RBAC/SoD, `PRACTICE` core shell | [02-foundation.md](brd/02-foundation.md), [13-module-practice.md](brd/13-module-practice.md), [ADR-0003](adr/0003-server-derived-identity.md) | `05/01/2027 – 22/01/2027` | `P0` Go | `#5` (`< P1`), `#7` (`< P1`), `#2` (`< 15/01/2027`) | **Scheduled** |
| **P2** | **Accounting Core Foundation:** Fiscal year (`FISCAL_YEAR_START_MONTH`), `TT 99/2025` & `TT 133/2016` COA, Art. 11.2 policy doc, accounting periods, opening balances | [03-module-gl.md](brd/03-module-gl.md), [ADR-0007](adr/0007-phase1-functional-currency.md) | `23/01/2027 – 05/02/2027` | `P1` | `#3` Functional currency (`< 15/01/2027`) | **Scheduled** |
| **P3** | **Module `GL` + Immutable `audit_logs` + Gapless Voucher Numbering** | [03-module-gl.md](brd/03-module-gl.md), [14-module-nfr.md](brd/14-module-nfr.md) | `06/02/2027 – 19/02/2027` | `P2` | `#2` SoD (`< 15/01/2027`) | **Scheduled** |
| **P4** | **Modules `CASH` / `bank` / `AP` / `AR` (core):** `≥ 5M` non-cash (`NĐ 181`, `NĐ 320`, `NĐ 144`), `30% EBITDA` loans, 3-way match, `NĐ 254 Đ9.2` deposit carve-out | [04-module-cash.md](brd/04-module-cash.md), [05-module-ap.md](brd/05-module-ap.md), [06-module-ar.md](brd/06-module-ar.md) | `20/02/2027 – 14/03/2027` | `P3` | `#1` Tax-Agent (`< 01/03/2027`) | **Scheduled** |
| **P5** | **Modules `INV` / `FA` / `COST`:** 4 costing methods, NRV (`TT 48/2019` + `TT 24/2022`), `TT 45/2013` + `1.6B` car cap, `154`/`621..627` WIP | [07-module-inv.md](brd/07-module-inv.md), [08-module-fa.md](brd/08-module-fa.md), [11-module-cost.md](brd/11-module-cost.md) | `15/03/2027 – 04/04/2027` | `P4` | — | **Scheduled** |
| **P6** | **Modules `TAX` / `PAY` (Parallel Statutory Track):** VAT `8%→10%`, CIT `15/17/20%` (`≤ 1B` exempt, `30%` cut `≤ 10B`), `READY_TO_SIGN` XML, BHXH `41/2024` + BHYT `51/2024` + 5-bracket PIT `109/2025` (`NĐ 253`, `TT 87`) | [09-module-pay.md](brd/09-module-pay.md), [10-module-tax.md](brd/10-module-tax.md), [ADR-0005 Tax](adr/0005-tax-agent-filing-signature.md) | `05/04/2027 – 28/04/2027` | `P4` (runs parallel with `P5` tail) | `#1` (`< 01/03/2027`) | **Scheduled** |
| **P7** | **Module `CLOSE` + `PRACTICE` Completion:** 4-step closing, `B 01-DN`..`B 09-DN` (90-day statutory), `PRACTICE` work queue, AML (`Luật 14/2022` & `NĐ 132/2026 Đ35a`), offboarding | [12-module-close.md](brd/12-module-close.md), [13-module-practice.md](brd/13-module-practice.md) | `29/04/2027 – 14/05/2027` | `P5`, `P6` | — | **Scheduled** |
| **P8** | **E-Invoice (Online-Only) + Full Offline Sync:** `NĐ 254/2026`, `TT 91/2026`, Outbox/Inbox sync, `restore_epoch`, encrypted drafts & attachments | [06-module-ar.md](brd/06-module-ar.md), [14-module-nfr.md](brd/14-module-nfr.md), [ADR-0005](adr/0005-hybrid-architecture.md) | `15/05/2027 – 31/05/2027` | `P1`, `P4` | `#6` (`< POC-05`), `#8` (`< POC-07`), `#7` (`< P1`) | **Scheduled** |
| **P9** | **Module `MIG`, Hardening, Backup/Restore Drill & Parallel Run / UAT:** `TT 200→99 Đ29.1`, `NĐ 356/2025` & `Luật 116/2025` hardening, encrypted backup/restore drill, `0 VND` tie-out | [15-module-mig.md](brd/15-module-mig.md), [PILOT_SELECTION.md](pilot/PILOT_SELECTION.md) | `01/05/2027 – 25/06/2027` (Parallel Run `11/05 – 25/06`, Go-Live `01/07/2027`) | `P6`, `P7`, `P8` | `#4` Pilot roster (`< 01/05/2027`, target `01/04/2027`) | **Scheduled** |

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
