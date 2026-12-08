# Target Workspace Structure & BRD Module Mapping

> **Status:** Approved Target Structure ([ADR-0009](../adr/0009-hybrid-architecture.md), [ADR-0010](../adr/0010-workspace-layering-and-crate-boundaries.md)).  
> **Scope Created in P0–P1:** Only `Cargo.toml` workspace, `crates/*`, `apps/*`, `migrations/*`, `tests/*`, `poc/`, and placeholder READMEs. Domain module subfolders are added only when their `SPEC-*` is `Approved`.

---

## 1. Approved Workspace Tree

```text
money-flow/
├── Cargo.toml                  # Virtual workspace (resolver = "3", edition = 2024)
├── rust-toolchain.toml         # Pinned stable toolchain compatible with edition 2024
├── deny.toml                   # Dependency ban rules (domain/app cannot depend on I/O)
├── .env.example                # 12-factor environment variables
├── crates/
│   ├── domain/                 # Pure: no I/O, no clock, no async, no axum/rusqlite
│   ├── app/                    # Use cases and ports (traits)
│   ├── store-sqlite/           # rusqlite adapter: writer actor, registry, migrator, backup
│   ├── sync/                   # Outbox/inbox, idempotency, conflict, restore_epoch (empty in P0–P1; P8 content)
│   ├── api/                    # Axum handlers, DTOs, auth extractor, ApiError mapping
│   └── testkit/                # Dev-only: temp DBs, fixtures, proptest generators, crash/clock simulators
├── apps/
│   ├── server/                 # Composition root: config -> store -> app -> api
│   └── tools/                  # CLI: migrate, backup/restore, integrity-check
├── migrations/
│   ├── registry/               # Embedded, versioned & checksummed SQL for registry.db
│   └── client/                 # Embedded, versioned & checksummed SQL for {company_id}.db
├── tests/
│   ├── accounting/             # Double-entry, rounding, closing, tax property tests
│   ├── isolation/              # DB-per-client + company_id cross-tenant leak tests
│   ├── sync/                   # Outbox/inbox idempotency, restore_epoch, period-closed tests
│   └── crash/                  # Mid-transaction crash & gapless numbering tests
├── poc/                        # POC-00..19 harnesses
├── frontend/                   # P1+ (Decision #7); README placeholder only in P0–P1
├── desktop/                    # NOT created (only if Owner Decision #7 requires Tauri 2)
├── deployment/                 # Packaging & service templates (README placeholder)
└── scripts/                    # Operational helper scripts (README placeholder)
```

---

## 2. Layering & Dependency Rules (`ADR-0010`)

1. **Layering by Crate (Not Crate-per-Module):** BRD modules live as subfolders inside `crates/domain/src/` and `crates/app/src/`. Split a module into its own crate only via an explicit ADR when a hard compile-time boundary needs enforcing.
2. **Strict Dependency Graph (`deny.toml`):**
   - `domain` → **only** `rust_decimal`, `serde`, `uuid`, `thiserror`.
   - `app` → `domain` (plus `thiserror`, `serde`, `uuid` as needed; **never** `axum`, `rusqlite`, `tokio`, `sqlx`).
   - `store-sqlite`, `sync`, `api` → `app` (and `domain` types via `app`).
   - `apps/server`, `apps/tools` → wire everything.
   - `testkit` → dev-only.
3. **No Clock Inside `domain`:** `domain` receives server-assigned timestamps and official voucher numbers via parameters or `app` port traits (`Clock`, `Sequencer`).
4. **Embedded Checksummed Migrations:** SQL migrations live in `/migrations/{registry,client}`, are embedded into the binary, and every file is versioned and SHA-256 checksummed before execution.

---

## 3. Phase Rollout Table

| Phase | Crates & Folders Active / Populated |
|---|---|
| **P0** | Workspace skeleton (`Cargo.toml`, `crates/*`, `apps/*`, `migrations/*/0001_init.sql`, `tests/*`), `poc/` (`POC-00..19`) |
| **P1** | `store-sqlite` (registry, writer actor, backup), `api` (Argon2id + server sessions, RBAC), `apps/server`, `apps/tools`, `tests/isolation` |
| **P2–P3** | `domain/gl`, `app/gl`, `migrations/client` (`GL` schema + `audit_logs`), `tests/accounting`, `tests/crash` |
| **P4–P7** | `domain/{cash,ap,ar,inv,fa,pay,tax,cost,close,practice}`, `app/{...}`, `tests/accounting`, `frontend/` |
| **P8** | `sync/` (`Outbox`/`Inbox`, `restore_epoch`), `api` sync/e-invoice endpoints, `tests/sync`, optional `desktop/` |
| **P9** | `domain/mig`, `app/mig`, `deployment/`, `scripts/`, pilot UAT & cutover |

---

## 4. BRD Module → Folder Mapping (13/13 Modules)

| # | BRD Module | BRD Source | Target Folder (`domain/` & `app/`) / Crate | Phase |
|---|---|---|---|---|
| **1** | **GL** | [03-module-gl.md](../brd/03-module-gl.md) | `domain/gl` + `app/gl` (`coa`, `periods`, `journals`) | `P2`–`P3` |
| **2** | **CASH** | [04-module-cash.md](../brd/04-module-cash.md) | `domain/cash` + `app/cash` (`cash`, `bank`, `loans`) | `P4` |
| **3** | **AP** | [05-module-ap.md](../brd/05-module-ap.md) | `domain/ap` + `app/ap` (`purchasing`, `fct`) | `P4` |
| **4** | **AR** | [06-module-ar.md](../brd/06-module-ar.md) | `domain/ar` + `app/ar` (`sales`, `e_invoice`) | `P4`, `P8` |
| **5** | **INV** | [07-module-inv.md](../brd/07-module-inv.md) | `domain/inv` + `app/inv` (`inventory`, `costing`) | `P5` |
| **6** | **FA** | [08-module-fa.md](../brd/08-module-fa.md) | `domain/fa` + `app/fa` (`fixed_assets`, `tools_242`) | `P5` |
| **7** | **PAY** | [09-module-pay.md](../brd/09-module-pay.md) | `domain/pay` + `app/pay` (`payroll`, `insurance`, `pit`) | `P6` |
| **8** | **TAX** | [10-module-tax.md](../brd/10-module-tax.md) | `domain/tax` + `app/tax` (`vat`, `cit`, `pit`, `fct`) | `P6` |
| **9** | **COST** | [11-module-cost.md](../brd/11-module-cost.md) | `domain/cost` + `app/cost` (`costing`, `budget`) | `P5` |
| **10** | **CLOSE** | [12-module-close.md](../brd/12-module-close.md) | `domain/close` + `app/close` (`closing`, `reports`) | `P7` |
| **11** | **PRACTICE** | [13-module-practice.md](../brd/13-module-practice.md) | `domain/practice` + `app/practice` (`firm`, `clients`, `aml`, `work_queue`) | `P1`, `P7` |
| **12** | **NFR** | [14-module-nfr.md](../brd/14-module-nfr.md) | `store-sqlite`, `api`, `sync`, `apps/server` | `P1`, `P8` |
| **13** | **MIG** | [15-module-mig.md](../brd/15-module-mig.md) | `domain/mig` + `app/mig` + `apps/tools` *(mid-year cutover 30/06/2027, no TT 200 conversion, `ASM-MIG-001`)* | `P9` |

---

## 5. Differences from the Earlier Proposal
- Merged `crates/shared` and 12–17 separate module crates into `crates/domain` and `crates/app` with module subfolders.
- Folded scattered infrastructure crates (`database`, `authentication`, `authorization`, `backup`, `logging`) into `crates/store-sqlite`, `crates/api`, and `apps/server` (keeping `crates/sync` separate for P8 isolation).
- Added `crates/testkit` (dev-only test helpers/simulators) and `poc/` (`POC-00..19` harnesses).
