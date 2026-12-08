# Target Workspace Structure & BRD Module Mapping

> **Status:** Target Architecture Specification ([ADR-0009](../adr/0009-hybrid-architecture.md)). **No business/domain code exists in this layout yet** (clean restart from `docs/brd/`).

---

## 1. Workspace Layout

```text
money-flow/
├── apps/
│   └── server/                      # Axum 0.8 + Tokio composition root, HTTP handlers, DTOs, SPA/PWA serving
├── crates/
│   ├── shared/                      # Money (Decimal), dates, IDs, AccountingError, common port traits (zero I/O)
│   ├── infrastructure/
│   │   ├── database/                # rusqlite connection manager, single-writer actors (BEGIN IMMEDIATE), SQLite adapters, fleet migrator
│   │   ├── authentication/          # Argon2id password hashing + server-side sessions in registry.db (ADR-0003)
│   │   ├── authorization/           # RBAC role guards, Maker != Checker SoD, tenant (company_id) isolation
│   │   ├── backup/                  # Online Backup API / VACUUM INTO, encrypted archives, restore_epoch, integrity_check
│   │   ├── synchronization/         # Inbox/Outbox command processor, UUID idempotency, state machine, attachment sync
│   │   └── logging/                 # tracing subscribers, structured audit & diagnostic hooks
│   └── modules/                     # Pure domain + application + port traits (no rusqlite/axum imports)
│       ├── general_ledger/          # GL + chart_of_accounts
│       ├── cash_bank/               # cash + bank
│       ├── purchasing/              # AP
│       ├── sales_einvoice/          # sales + e_invoice (online-only)
│       ├── inventory/               # INV
│       ├── fixed_assets/            # FA
│       ├── payroll/                 # PAY
│       ├── tax/                     # TAX
│       ├── costing_budget/          # costing + budget
│       ├── close_reports/           # reports + statutory 4-step close workflow
│       ├── practice/                # firm_management + client_management (incl. work queue, AML, offboarding)
│       └── migration/               # MIG (mid-year cutover: opening balance 30/06/2027, YTD import, tie-out, regime switch, exit export; no TT 200 conversion)
├── frontend/                        # React + TypeScript + Ant Design + TanStack Query (PWA default)
├── desktop/                         # Optional Tauri 2 + local SQLite shell (ONLY if Owner Decision #7 requires it)
├── migrations/
│   ├── registry/                    # SQL migrations for registry.db
│   └── client/                      # SQL migrations for per-client {company_id}.db (schema_version tracked)
└── tests/
    ├── unit/                        # Pure domain & arithmetic tests
    ├── integration/                 # Real SQLite file ACID, migration, & HTTP tests (no Testcontainers)
    ├── accounting/                  # Double-entry, TT 99/TT 133, closing, tax property tests
    ├── isolation/                   # DB-per-client + company_id cross-tenant leak tests
    └── synchronization/             # Outbox/Inbox idempotency, restore_epoch, period-closed rejection, crash tests
```

---

## 2. Boundary & Crate Granularity Rules

1. **Pure Modules (`domain` + `application` + `ports`):** Every business module contains pure domain entities/invariants (`rust_decimal::Decimal` only), application use-cases, and repository/external port traits. **All SQLite (`rusqlite`) adapters live in `crates/infrastructure/database`**, never inside domain modules.
2. **Pragmatic Crate Splitting:** Group cohesive submodules (`general_ledger` + `chart_of_accounts`, `cash` + `bank`, `sales` + `e_invoice`, `costing` + `budget`, `firm_management` + `client_management`) inside a module crate unless a strict compile-time dependency boundary genuinely requires separate crates.
3. **No Unmapped Modules:** Every module in the workspace maps 1-to-1 to an approved BRD document in `docs/brd/`.

---

## 3. BRD Module ↔ Workspace Mapping (13/13 Modules)

| # | BRD Module | BRD Source | Target Crate(s) / Submodule(s) | Key Responsibilities & Review Additions |
|---|---|---|---|---|
| **1** | **GL** | [03-module-gl.md](../brd/03-module-gl.md) | `modules/general_ledger` (`general_ledger`, `chart_of_accounts`) | `TT 99/2025` & `TT 133/2016` COA, Art. 11.2 policy doc, double-entry validation, gapless server-assigned voucher numbering, `VND` Phase 1 ([ADR-0007](../adr/0007-phase1-functional-currency.md)) |
| **2** | **CASH** | [04-module-cash.md](../brd/04-module-cash.md) | `modules/cash_bank` (`cash`, `bank`) | Receipts/payments, negative-cash block, `≥ 5M VND` non-cash rule (`NĐ 181`, `NĐ 320`, `NĐ 144`), `30% EBITDA` loan tracking (`NĐ 255/2026`) |
| **3** | **AP** | [05-module-ap.md](../brd/05-module-ap.md) | `modules/purchasing` | PO, GR, XML intake & validation, 3-way match, imports, FCT (`TT 103/2014`), no-invoice schedule |
| **4** | **AR** | [06-module-ar.md](../brd/06-module-ar.md) | `modules/sales_einvoice` (`sales`, `e_invoice`) | Revenue vs. invoice timing (`NĐ 254 Đ9.2` deposit carve-out), POS e-invoice, `TT 91/2026` error notices; **e-invoice transmission is online-only** |
| **5** | **INV** | [07-module-inv.md](../brd/07-module-inv.md) | `modules/inventory` | Receipts/issues/transfers, 4 costing methods, lots/serials, promo summary invoice (`NĐ 254 Đ10.6`), NRV (`TT 48/2019` + `TT 24/2022` + `QĐ 1760`) |
| **6** | **FA** | [08-module-fa.md](../brd/08-module-fa.md) | `modules/fixed_assets` | Capitalisation (`≥ 30M`, `TT 45/2013`), parallel accounting vs. tax depreciation (`1.6B` 9-seat cap `NĐ 320/2025`), tools/242 |
| **7** | **PAY** | [09-module-pay.md](../brd/09-module-pay.md) | `modules/payroll` | Gross↔Net, BHXH (`41/2024`, `20×` ref), BHYT (`51/2024 Đ13`), BHTN (`74/2025`), 5-bracket PIT (`109/2025`, `NĐ 253/2026`, `TT 87/2026`), encrypted PII (`NĐ 356/2025`) |
| **8** | **TAX** | [10-module-tax.md](../brd/10-module-tax.md) | `modules/tax` | VAT `8%→10%` (`NQ 204/2025`), CIT (`15/17/20%`, `≤ 1B` exempt, `30%` cut `≤ 10B`), 5-yr loss, KHBS (`108/2025`), `READY_TO_SIGN` XML + `Signer` trait ([ADR-0005 Tax](../adr/0005-tax-agent-filing-signature.md)) |
| **9** | **COST** | [11-module-cost.md](../brd/11-module-cost.md) | `modules/costing_budget` (`costing`, `budget`) | Cost centres, project/job WIP (`154` vs `621/622/627`), overhead allocation, contract margin, budget vs. actual |
| **10** | **CLOSE** | [12-module-close.md](../brd/12-module-close.md) | `modules/close_reports` (`reports`, `closing`) | 4-step closing, FX revaluation, 90-day statutory FS (`B 01-DN`..`B 09-DN`), period lock enforcement (`PERIOD_CLOSED` for stale sync commands) |
| **11** | **PRACTICE** | [13-module-practice.md](../brd/13-module-practice.md) | `modules/practice` (`firm_management`, `client_management`) | Onboarding, fees, doc collection, deadline calendar, **work queue**, **Maker-Checker**, **AML (`Luật 14/2022` & `NĐ 132/2026 Đ35a`)**, **offboarding & exit export**; registry sync via outbox |
| **12** | **NFR** | [14-module-nfr.md](../brd/14-module-nfr.md) | `infrastructure/{authentication, authorization, backup, logging, synchronization}` | Argon2id + sessions (`registry.db`), SoD (`ADR-0006`), immutable `audit_logs`, encrypted backups (`RPO 24h`/`RTO 4h`), offline draft encryption & remote wipe, `NĐ 356/2025` 2d/15d SLA, `Luật 116/2025` |
| **13** | **MIG** | [15-module-mig.md](../brd/15-module-mig.md) | `modules/migration` *(new)* | Import/export, mid-year cutover (opening balances `30/06/2027`, YTD import, tie-out; no TT 200 conversion, `ASM-MIG-001`), regime switch, paper receipt cutoff (`NĐ 254 Đ44.2`), parallel run, `01/07/2027` cutover ([PILOT_SELECTION.md](../pilot/PILOT_SELECTION.md)) |
