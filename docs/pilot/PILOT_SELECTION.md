# Pilot Client Selection & Cutover Plan (`01/07/2027`)

> **Confidentiality Rule (`AGENTS.md` §5):** Do **not** record real client names, tax codes, or confidential data in this repository. Use anonymized slots (`PILOT-01` .. `PILOT-05`).  
> **Decision Deadline:** `< 01/05/2027` (Owner: Vincent). Related: [ADR-0008](../adr/0008-pilot-client-selection.md), [15-module-mig.md](../brd/15-module-mig.md).

---

## 1. Mandatory Coverage Matrix (`Regime × Industry`)

Select **3 to 5 pilot client companies** satisfying **all four** cells across the cohort:

| Slot | Accounting Regime | Primary Industry | Key Modules Exercised |
|---|---|---|---|
| `PILOT-01` | **TT 99/2025/TT-BTC** | **Trading** (hàng hóa, kho) | `GL`, `CASH`, `INV` (4 costing / NRV), `AP`, `AR`, `TAX` |
| `PILOT-02` | **TT 99/2025/TT-BTC** | **Services** (dịch vụ / hợp đồng) | `GL`, `CASH`, `COST` (project/job), `PAY` (BHXH/PIT), `TAX` |
| `PILOT-03` | **TT 133/2016/TT-BTC** | **Trading or Services (SME)** | `GL` (`154`/`642` SME COA), `CASH`, `AP`, `AR`, `CLOSE` |
| `PILOT-04` *(optional)* | **TT 99/2025** or **TT 133/2016** | **Mixed / Multi-branch / FX** | FX transactions, `FA` (1.6B cap), `TAX` mixed-use VAT |
| `PILOT-05` *(optional)* | **TT 133/2016** | **Micro / High-volume e-invoice** | `AR` POS/cash-register (`NĐ 254 Đ10.9.b`), `TAX` `8%→10%` |

---

## 2. Weighted Scoring Rubric (100 Points)

| Criterion | Weight | Scoring Guide (0 = Poor, Full = Ideal) |
|---|---|---|
| **1. Regime & Industry Diversity** | **25%** | Fills an uncovered cell in `TT 99/2025 × TT 133/2016` and `Trading × Services`. |
| **2. Clean Opening Balances** | **25%** | Reconciled trial balance, AR/AP aging, and inventory count as of `30/04/2027` (or `31/12/2026` + YTD). |
| **3. Representative Complexity** | **20%** | Exercises `≥ 5M` non-cash rule, `PAY` BHXH/PIT, and `TAX` `8%→10%` straddle-date / `NĐ 254`. |
| **4. Staff & Client Readiness** | **15%** | Assigned *Client-facing Accountant* + responsive *Client Director* for UAT sign-off. |
| **5. Manageable Risk Blast Radius** | **15%** | Moderate volume (`100–500` vouchers/month), `VND` functional currency ([ADR-0007](../adr/0007-phase1-functional-currency.md)). |

*Minimum qualifying score:* **≥ 70 / 100**.

*Eligibility gate (`ASM-MIG-001`):* a candidate's books must already be kept under `TT 99/2025` or `TT 133/2016`. A client still on `TT 200/2014` must be cleaned up before import and is not eligible until then.

---

## 3. Backward Schedule from `01/07/2027` Go-Live

| Target Date | Milestone | Owner | Exit Artifact |
|---|---|---|---|
| **`< 01/05/2027`** | Lock 3–5 anonymized pilot slots (`PILOT-01..05`) | Vincent | Signed offline pilot roster |
| **`01/05/2027 – 10/05/2027`** | Extract & validate opening balances; map legacy COA to `TT 99/2025` or `TT 133/2016` COA (`MIG`; source already on TT 99/TT 133 per `ASM-MIG-001`, no TT 200 conversion) | Tech + *Client-facing Accountant* | Zero-imbalance opening trial balance |
| **`11/05/2027 – 20/06/2027`** | **Parallel Run (Month 05/2027 & partial 06/2027):** dual-entry in legacy + `money-flow` | *Client-facing Accountant* + *Chief Accountant* | Tie-out report per pilot |
| **`21/06/2027 – 25/06/2027`** | **Go/No-Go Review** & UAT Sign-off | Vincent + *Chief Accountant* | UAT Sign-off (`15-module-mig.md` §11) |
| **`30/06/2027`** | Freeze legacy entry, final cutover snapshot & backup | Tech / System Admin | Verified SQLite backup + SHA-256 |
| **`01/07/2027`** | **Production Cutover (Go-Live)** | All | Live operations on `money-flow` |

---

## 4. Hard Go / No-Go Criteria (`25/06/2027`)

All 4 gates must pass for **every** pilot client before `01/07/2027` cutover:
1. **`0 VND` Tie-Out:** Trial balance, GL–subledger (`AP`, `AR`, `INV`, `FA`, `CASH`), and VAT/PIT return totals match legacy books to **`0 VND`**.
2. **Zero P0/S1 Defects:** No open data-corruption, period-lock bypass, or double-entry invariant failures.
3. **100% Audit Trail Completeness:** Every `POST`, `VOID`, `PERIOD_CLOSE`, and `BACKUP` during parallel run has a matching `audit_logs` record with server-derived `actor`.
4. **Signed UAT Acceptance:** *Chief Accountant* and Vincent sign off `MIG` UAT checklist.
