# Implementation Roadmap (`money-flow`)

**Baseline:** Clean restart from BRD (`docs/brd/`), Go-live target `01/07/2027` ([ADR-0004](adr/0004-clean-restart.md)).  
**Dependency Order:** `P0-07` (Auth/Identity) → `GL` → `CASH` → `INV` → `AP/AR` → `FA` → `PAY` → `TAX` → `COST` → `CLOSE` → `PRACTICE` → `NFR` → `MIG`.

| Order | Task / Module | Scope Summary | BRD Source | Status |
|---|---|---|---|---|
| **0** | **P0-07: Foundation, Multi-Tenant Isolation & Server-Derived Identity** | `config.rs`, `auth.rs` (JWT `created_by`/`actor`), RBAC/SoD, `company_id` isolation, `audit_logs` | [02-foundation.md](brd/02-foundation.md), [ADR-0003](adr/0003-server-derived-identity.md) | **Scheduled** |
| **1** | **Module GL** (General Ledger) | Double-entry (`Debit = Credit > 0`), `TT 99/2025` & `TT 133/2016` COA, Art. 11.2 policy doc, FX, period lock | [03-module-gl.md](brd/03-module-gl.md) | **Scheduled** |
| **2** | **Module CASH** (Cash & Bank) | Receipts/payments, negative-cash block, `≥ 5M` non-cash (`NĐ 181 Đ26`, `NĐ 320`, `NĐ 144 Đ4`), loans (`30% EBITDA`) | [04-module-cash.md](brd/04-module-cash.md) | **Scheduled** |
| **3** | **Module INV** (Inventory & Costing) | Receipts/issues/transfers, 4 costing methods, lots/serials, promo summary invoice (`NĐ 254 Đ10.6`), NRV | [07-module-inv.md](brd/07-module-inv.md) | **Scheduled** |
| **4** | **Module AP** (Accounts Payable) | PO, GR, XML intake & validation, 3-way match, imports, FCT (`TT 103/2014`), no-invoice schedule | [05-module-ap.md](brd/05-module-ap.md) | **Scheduled** |
| **5** | **Module AR** (Accounts Receivable) | Revenue vs. invoice timing (`NĐ 254 Đ9.2` deposit carve-out), POS e-invoice, `TT 91/2026` error notices, credit limit | [06-module-ar.md](brd/06-module-ar.md) | **Scheduled** |
| **6** | **Module FA** (Fixed Assets & Tools) | Capitalisation (`≥ 30M`, `TT 45/2013`), parallel accounting vs. tax depreciation (`1.6B` 9-seat cap), tools/242 | [08-module-fa.md](brd/08-module-fa.md) | **Scheduled** |
| **7** | **Module PAY** (Payroll, Insurance & PIT) | Gross↔Net, BHXH (`41/2024`, `20×` ref, `0.03%/d`), BHTN (`74/2025`), 5-bracket PIT (`109/2025`), e-withholding | [09-module-pay.md](brd/09-module-pay.md) | **Scheduled** |
| **8** | **Module TAX** (Tax Compliance) | VAT `8%→10%`, CIT (`15/17/20%`, `≤ 1B` exempt, `30%` cut `≤ 10B`), 5-yr loss, KHBS (`108/2025`), XML export | [10-module-tax.md](brd/10-module-tax.md) | **Scheduled** |
| **9** | **Module COST** (Costing & Budgeting) | Cost centres, project/job WIP (`154` vs `621/622/627`), overhead allocation, margin, budget vs. actual | [11-module-cost.md](brd/11-module-cost.md) | **Scheduled** |
| **10** | **Module CLOSE** (Period Close & FS) | Close checklist, FX reval, accruals, 90-day FS (`Luật 88 Đ29.3`), `B 01-DN`..`B 09-DN`, drill-down, formula history | [12-module-close.md](brd/12-module-close.md) | **Scheduled** |
| **11** | **Module PRACTICE** (Practice Mgmt) | Onboarding, fees, doc queue, deadline calendar, Maker-Checker, offboarding, exit export, AML (`14/2022`) | [13-module-practice.md](brd/13-module-practice.md) | **Scheduled** |
| **12** | **Module NFR** (Non-Functional) | `TT 99 Đ28`, immutable audit log, Level-3 e-cert (`20/2023 Đ21.2`), PDP 2d/15d SLA & DPO (`NĐ 356`), 5-level cyber (`116/2025`), RPO/RTO | [14-module-nfr.md](brd/14-module-nfr.md) | **Scheduled** |
| **13** | **Module MIG** (Migration & UAT) | Import/export, `TT 200→99 Đ29.1` conversion, regime switch, paper receipt cutoff (`NĐ 254 Đ44.2`), parallel run, `01/07/2027` cutover | [15-module-mig.md](brd/15-module-mig.md) | **Scheduled** |

---

## Owner Decision Deadlines & Unblocked Modules (`F2`)

> All 4 decisions **Accepted (`2026-12-07`)** — see [OWNER_DECISIONS.md](OWNER_DECISIONS.md).

| Target / Review | Decision & Accepted ADR | Unblocked Modules |
|---|---|---|
| **Accepted (`2026-12-07`)** | SoD Approval Threshold — Option A (`NULL` at go-live; phase in `50M VND` Option B per client after 2 clean closes; `VOID` always Chief Accountant) ([ADR-0006](adr/0006-sod-approval-threshold.md)) | `P0-07`, `GL`, `CASH`, `PRACTICE` |
| **Accepted (`2026-12-07`)** | Phase 1 Functional Currency — Option A (`VND` only; schema stores multi-currency columns) ([ADR-0007](adr/0007-phase1-functional-currency.md)) | `GL`, `CLOSE`, `MIG` |
| **Accepted (`2026-12-07`)** | Tax-Agent E-Filing Signature — Option B (`READY_TO_SIGN` XML + `Signer` trait) ([ADR-0005](adr/0005-tax-agent-filing-signature.md)) | `TAX`, `PRACTICE` |
| **Accepted (`2026-12-07`); roster `< 01/04/2027`** | Pilot Clients (4 slots) for `01/07/2027` Cutover, hard `0 VND` tie-out ([ADR-0008](adr/0008-pilot-client-selection.md), [PILOT_SELECTION.md](pilot/PILOT_SELECTION.md)) | `MIG` |
