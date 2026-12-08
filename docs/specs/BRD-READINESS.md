# BRD Readiness Review (`2026-12-07`)

> **Scope:** `docs/brd/00-context.md` through `17-citation-audit-final.md`, `open-items.md`, `STATUS.md`, `docs/decisions.md`.  
> **Traceability Matrix:** [TRACEABILITY.csv](TRACEABILITY.csv) (**91 unique `BR-*` IDs**).  
> **Glossary:** [GLOSSARY.md](GLOSSARY.md).

---

## 1. Per-Module Counts & Readiness Verdict

| Module | Total BRs | Missing AC (`N`) | No Legal Source / `[VERIFY]` | `Ready` | `Needs-clarification` | `Blocked` | Verdict | Primary Blocking / Gap Reason |
|---|---:|---:|---:|---:|---:|---:|---|---|
| **COMP** (`01-legal-matrix`) | 20 | 20 | 0 *(20 `[VERIFY]`)* | 0 | 20 | 0 | **Partial** | Compliance matrix rows lack Given/When/Then ACs; `BR-COMP-015` decree replacing `NĐ 130/2018` deferred; `BR-COMP-020` understated. |
| **GL** (`03-module-gl`) | 4 | 0 | 1 (`BR-GL-003`) | 1 | 3 | 0 | **Partial** | Unblocked for `SPEC-GL-001` via provisional defaults (`#1` SoD, `#2` VND); needs owner confirmation & CIT FX rule tag cleanup. |
| **CASH** (`04-module-cash`) | 4 | 1 (`BR-CASH-004`) | 1 (`BR-CASH-004`) | 4 | 0 | 0 | **Partial** | `BR-CASH-001..003` Ready; `BR-CASH-004` loan interest lacks AC & statutory/contractual rounding cite. |
| **AP** (`05-module-ap`) | 4 | 1 (`BR-AP-004`) | 0 *(4 `[VERIFY]`)* | 0 | 4 | 0 | **Partial** | `BR-AP-004` FCT lacks AC & industry % table (`TT 103/2014` in corpus, needs extraction into spec). |
| **AR** (`06-module-ar`) | 3 | 0 | 0 *(3 `[VERIFY]`)* | 0 | 3 | 0 | **Partial** | `BR-AR-003` doubtful debt relies on `TT 48/2019` base text (`NOT FOUND` as direct download; `TT 24/2022` + `QĐ 1760` attached). |
| **INV** (`07-module-inv`) | 4 | 1 (`BR-INV-004`) | 0 *(1 `[VERIFY]`)* | 3 | 1 | 0 | **Partial** | `BR-INV-004` NRV relies on `TT 48/2019` base text (`NOT FOUND` as direct download) and lacks AC. |
| **FA** (`08-module-fa`) | 4 | 2 (`003`, `004`) | 2 (`003`, `004`) | 2 | 2 | 0 | **Partial** | `BR-FA-003` (tools/242), `BR-FA-004` (disposal/count) lack ACs & explicit statutory cites. |
| **PAY** (`09-module-pay`) | 2 | 0 | 0 *(2 `[VERIFY]`)* | 0 | 2 | 0 | **Partial** | Needs update for `TT 87/2026 Đ3` (`3M` dependant income), `NĐ 253/2026` (`5M` 10% withholding), `Luật 51/2024` BHYT, `NĐ 283/2026`. |
| **TAX** (`10-module-tax`) | 3 | 1 (`BR-TAX-003`) | 0 *(2 `[VERIFY]`)* | 1 | 2 | 0 | **Partial** | `BR-TAX-003` (CIT bands/1B exempt/30% cut) lacks explicit AC; blocked on Owner Decision `#3` (Tax-Agent signature). |
| **COST** (`11-module-cost`) | 3 | 1 (`BR-COST-003`) | 2 (`001`, `002`) | 1 | 2 | 0 | **Partial** | `BR-COST-001..002` are management accounting rules; `BR-COST-003` lacks AC. |
| **CLOSE** (`12-module-close`) | 3 | 1 (`BR-CLOSE-003`) | 0 *(3 `[VERIFY]`)* | 0 | 3 | 0 | **Partial** | `BR-CLOSE-003` lacks AC; `BR-CLOSE-001` depends on `#2` (VND Phase 1). |
| **PRAC** (`13-module-practice`) | 3 | 0 | 0 | 3 | 0 | 0 | **Ready** | `BR-PRAC-001..003` Ready (`BR-PRAC-003` & `BR-COMP-020` updated `2026-12-08` with `Luật 14/2022` + `NĐ 132/2026 Đ35a` + SBV reporting); `BR-PRAC-002` depends on `#1` (SoD). |
| **NFR** (`14-module-nfr`) | 22 | 20 (`001..008`, `010..013`, `015..022`) | 9 (`014..022` operational) | 7 | 15 | 0 | **Partial** | 20/22 NFRs lack ACs; `BR-NFR-015/016` pending `POC-00..19` & `#5–#8`; `BR-NFR-011` needs `NĐ 330/2026` & `Luật 116/2025` alignment. |
| **MIG** (`15-module-mig`) | 12 | 4 (`001`, `002`, `004`, `005`) | 7 (`006..012` operational) | 7 (`006..012`) | 4 | 0 *(1 Closed: `BR-MIG-003`)* | **Partial** | `BR-MIG-003` Closed (obsolete, `ASM-MIG-001`). `BR-MIG-006..012` Ready (`D16` locked `Q5–Q8` defaults); `001`, `002`, `004`, `005` need Given/When/Then ACs; `#4` Pilot roster pending. |
| **TOTAL** | **91** | **52** | **22** | **28** | **62** | **0** *(+1 Closed)* | **Partial** | 0 modules fully `Ready` without spec-level AC authoring & owner confirmation. Check: 28 Ready + 62 Needs-clarification + 0 Blocked + 1 Closed = 91. |

---

## 2. Detailed Gap Analysis

### 2.1 BRs Without Testable Acceptance Criteria (`52/91`)
- `BR-COMP-001..020` (20): Compliance matrix rows cite statutes without Given/When/Then assertions.
- `BR-NFR-001..008`, `BR-NFR-010..013`, `BR-NFR-015..022` (20): Only `BR-NFR-009` and `BR-NFR-014` have explicit ACs in `14-module-nfr.md`.
- `BR-MIG-001`, `002`, `004`, `005` (4): `15-module-mig.md` states requirements without Given/When/Then ACs (`BR-MIG-003` Closed, AC not applicable).
- Module gaps (8): `BR-AP-004`, `BR-CASH-004`, `BR-CLOSE-003`, `BR-COST-003`, `BR-FA-003`, `BR-FA-004`, `BR-INV-004`, `BR-TAX-003`.

### 2.2 BRs Without a Statutory Legal Source
- Management / internal accounting rules (valid, but must be tagged `Internal/Management` rather than `[VERIFY]`): `BR-GL-003` (expense allocation), `BR-CASH-004` (loan interest day-count `365`), `BR-FA-003`, `BR-FA-004`, `BR-COST-001`, `BR-COST-002`, `BR-COST-003`, operational NFRs `BR-NFR-014..022`, and `BR-MIG-006..012` (mid-year cutover, tagged *operational requirement (no legal text)*).

### 2.3 Duplicated or Overlapping BRs
1. `BR-NFR-001..007` (`TT 99/2025 Đ28`) overlap with `BR-COMP-002` (`TT 99 Đ28`) and `BR-NFR-009` (immutable audit log vs `BR-NFR-003/004`).
2. `BR-NFR-008` (`RBAC & company_id`) overlaps with `BR-PRAC-001` (`company_id` isolation).
3. `BR-PRAC-002` (`Maker != Checker`) overlaps with `BR-NFR-008` and [ADR-0006](../adr/0006-sod-approval-threshold.md).
4. `BR-COMP-006` / `BR-COMP-007` (`≥ 5M VND` non-cash) overlap with `BR-CASH-002` and `BR-AP-003`.
5. `BR-COMP-014` (FX) overlaps with `BR-GL-002` and `BR-CLOSE-001`.

### 2.4 Contradictions Against Downloaded Legal Texts & Audit Reports
1. ~~**CRITICAL — `BR-MIG-003` (`TT 99/2025 Đ29` balance conversion):** conflict between `16-audit-report.md` and `17-citation-audit-final.md`.~~ **Moot — closed `2026-12-08`:** `BR-MIG-003` is *Out of scope (obsolete)* (`ASM-MIG-001`); no `TT 200→99` conversion is built, so no `Đ29` verification or mapping table is required before `SPEC-MIG-001`.
2. ~~**AML Understatement (`BR-COMP-020` & `BR-PRAC-003`):**~~ **Resolved `2026-12-08`:** Updated `BR-COMP-020` (`01-legal-matrix.md`) and `BR-PRAC-003` (`13-module-practice.md`) with SBV reporting duties (`Luật 14/2022 Đ25–26`) and `NĐ 132/2026 Đ3 / Đ35a` penalties (2× for organizations per `Đ6.2`).
3. ~~**PIT Threshold Drift (`BR-COMP-008` / `09-module-pay.md`):**~~ **Resolved `2026-12-08`:** Verified against `Official_text/` and updated `BR-COMP-008` (`01-legal-matrix.md`) and `09-module-pay.md` (`BR-PAY-001`, §5, §12) with `TT 87/2026 Đ3.1` (`≤ 3,000,000 VND/month` dependant income) and `NĐ 253/2026 Đ50.2` (`10%` casual withholding from `≥ 5,000,000 VND/time`).
4. ~~**Concurrency Target Mismatch (`BR-NFR-016` vs `ADR-0009`):**~~ **Resolved `2026-12-08`:** `BR-NFR-016` aligned to `20` concurrent users for design/acceptance; `POC-02` additionally measures `50` as informational headroom (not a pass/fail gate unless Vincent sets a threshold).
5. **Attached Base Texts Resolved (`2026-12-07`):** `16/VBHN-BTC` (`2022_609 + 610_16-VBHN-BTC.pdf`, text-layer consolidating `TT 48/2019` + `TT 24/2022`) and `Luật BHYT 25/2008/QH12` (`.pdf` + `.doc`) are now attached in `Official_text/`, resolving the earlier `NOT FOUND` base-text gaps for `BR-AR-003`, `BR-INV-004`, and `BR-COMP-012`.
6. ~~**Repealed Statutes Guard (`BR-COMP-017`):**~~ **Resolved `2026-12-08`:** `BR-COMP-017` (`01-legal-matrix.md`) now cites `Luật 116/2025/QH15` + `NĐ 330/2026/NĐ-CP` and explicitly marks `Luật ATTTM 86/2015` & `Luật ANM 24/2018` as *repealed effective `01/07/2026` per `Luật 116/2025 Đ44.2`*.

### 2.5 Ambiguous Terms Requiring Glossary Entry
See [GLOSSARY.md](GLOSSARY.md) (`Vốn chủ sở hữu` / `TK 4118`, `TK 154` vs `621/622/627`, `Chênh lệch tạm thời` vs `vĩnh viễn`, `Mức tham chiếu`, `ACCEPTED` vs `POSTED_CENTRALLY`, `restore_epoch`, `Maker != Checker`, `Quy chế hạch toán kế toán`).

---

## 3. Cross-Module Dependencies & Circularity Check

- **Primary DAG:** `COMP / NFR` → `GL` → `CASH` → `INV / AP / AR / FA` → `COST / PAY / TAX` → `CLOSE` → `PRACTICE / MIG`.
- **Potential Circularity (`GL` ↔ `INV / FA / PAY / TAX` ↔ `CLOSE`):** Subledgers (`CASH`, `AP`, `AR`, `INV`, `FA`, `PAY`) post summary journals into `GL`, while `TAX` and `CLOSE` read `GL` balances and post tax/closing entries back into `GL`.
- **Resolution Rule:** `GL` acts as a **pure append-only ledger sink** — `GL` **never** calls subledger modules at runtime. `TAX` and `CLOSE` read `GL` balance snapshots (`BTreeMap`) and submit new balanced `GL` vouchers through `GL`'s public port. **Zero circular crate dependencies.**
