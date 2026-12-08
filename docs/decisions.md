# Decisions Index — `money-flow`

> Formal Architecture Decision Records live in [docs/adr/](adr/). `D0`–`D4` have been migrated to [ADR-0002](adr/0002-brd-id-scheme-and-audit-handling.md).

**Approved by:** Vincent  
**Date:** 30/11/2026 (Updated `2026-12-07`)

---

## D0 — Repository facts & git archaeology

- Repo path: `/mnt/d/money-flow`
- Branch: `main`
- HEAD commit: `bd7c6429f1da73d143f25570e3a3b47c22534203` ("Merge branch 'p0-4/period-guard'")
- **`id-map.csv`:** never committed. Created 30/11/2026 in the working tree (untracked) during this session; absent from git history because it is new.
- **`REQ-*`, `OP-*`, `E-*` IDs:** searched across **all commits and all paths** in git history — **zero matches**. These ID families have never existed in this repository. Their absence is therefore not a deletion: there is no older version to recover, and nothing is MISSING.
- `D-14` (prefix list): no match in the working tree or git history — treated as an external document.

## D1 — Prefix FA

Keep prefix `FA`. Fixed assets are neither costing (`COST`) nor general ledger (`GL`).
→ `BR-FA-001`, `BR-FA-002`, `BR-FA-003`, `BR-FA-004` unchanged.

## D2 — Prefix MIG; no requirement renames

Keep prefix `MIG`. `FIRM` is accounting-firm practice management, not data migration.
→ `BR-MIG-001`, `BR-MIG-002`, `BR-MIG-003`, `BR-MIG-004`, `BR-MIG-005` unchanged.

**Keep every existing `BR-<MODULE>-NNN` ID, including `COMP` and `NFR`. Do not rename any requirement ID. `id-map.csv` is NOT to be applied** (the file remains in the working tree as a record only; its 48 `rename` rows are void).

## D3 — REQ / OP / E

- **REQ = `BR-*`** (current requirement IDs; no new `REQ-*` family).
- **OP IDs:** assign `OP-001`.. only to items already present in `open-items.md`. Assignment (no new items created):

  | OP ID | open-items.md item |
  |---|---|
  | OP-001 | §1 [VERIFY] group 1 — Go-live date & full text of TT 99/2025 |
  | OP-002 | §1 [VERIFY] group 2 — current E-Invoice instrument |
  | OP-003 | §1 [VERIFY] group 3 — current VAT/CIT/PIT/QLT instruments |
  | OP-004 | §1 [VERIFY] group 4 — current PDP instrument |
  | OP-005 | §1 [VERIFY] group 5 — TT 133/2016 & Luật Kế toán 88 |
  | OP-006 | §1 [VERIFY] group 6 — FX, TSCĐ depreciation, transfer pricing, FCT |
  | OP-007 | §1 [VERIFY] group 7 — BHXH, e-transaction, cybersecurity, AML, SCT |
  | OP-008 | §2 Open question 1 — Go-live date |
  | OP-009 | §2 Open question 2 — tax-agent function |
  | OP-010 | §2 Open question 3 — SoD approval threshold |
  | OP-011 | §2 Open question 4 — detailed business scope |

- **E IDs:** do not create. Search result: no `E-*` edge-case IDs ever existed in this repository (full history, all paths) → there is no older version to list and no content marked MISSING within repo scope.

## D4 — Range shorthand expansion

Expand every range shorthand (e.g. `BR-COMP-005..008`) into its explicit ID list so checkers can read it. **Change nothing else.** Sites:

1. `16-audit-report.md` line 16 — `BR-COMP-005..008`, `BR-COMP-010..011`
2. `16-audit-report.md` line 17 — `BR-NFR-001..007`
3. `16-audit-report.md` line 20 — `BR-COMP-012..015`
4. `17-citation-audit-final.md` line 11 — `BR-COMP-001..020`
5. `17-citation-audit-final.md` line 63 — `BR-COMP-005..011`
6. `STATUS.md` line 6 — `` `BR-COMP-001`..`020` ``

Other audit corrections (e.g. TT 93/2026 mischaracterization in `16-audit-report.md`) remain pending separate approval.

---

## D5 — Group A: Restore `backend/`, `docs/plan/`, and root docs; keep root placeholder until `backend/` compiles

- **Date:** `2026-12-07`
- **Conflict:** `backend/` (56 files), `docs/plan/` (7 files), and 5 root docs (`APP_CONTEXT.md`, `DEV_STATUS.md`, `DEV_STATUS.new.md`, `PREREQUISITES.md`, `PROJECT.md`) were marked `D` (deleted) in the working tree while still present at `HEAD` (`bd7c642`).
- **Decision:** Treat the uncommitted deletion as accidental and restore all 68 files via `git restore`. Keep root `Cargo.toml` + `src/main.rs` as a temporary placeholder rather than converting to a Cargo workspace (`members = ["backend"]`) because `backend/` at `HEAD` fails to compile (`12` errors in `backend (lib)`, `50` errors in `backend (lib test)`, `cargo fmt --check` exit `1`). Fix of `backend/` compile/test failures is **Deferred** (no application logic modified in this conflict-resolution pass).
- **Affected Files:** `backend/**`, `docs/plan/**`, `APP_CONTEXT.md`, `DEV_STATUS.md`, `DEV_STATUS.new.md`, `PREREQUISITES.md`, `PROJECT.md`, `Cargo.toml`, `src/main.rs`.

---

## D6 — Group B: Align stale docs, remove duplicate `1/plan/`, sync `DEVELOPER_GUIDELINES.md`, write `README.md`

- **Date:** `2026-12-07`
- **Conflict:** `AGENTS.md:6-24` claimed 42 passing tests while `backend/` fails to compile; `docs/brd/STATUS.md:21` stated `none attached -> not found` instead of `42 verified`; untracked `1/plan/` duplicated `docs/plan/` (7/7 byte-identical); `docs/discovery/DEVELOPMENT_GUIDELINES.md` diverged in name from `DEVELOPER_GUIDELINES.md`; `README.md` was a 1-line stub.
- **Decision:** Update `AGENTS.md:6-24` with observed `HEAD` compile/fmt/clippy results; update `docs/brd/STATUS.md:21` to `42 verified` and list remaining missing texts; remove `1/` after SHA-256 verification and external backup; rename `docs/discovery/DEVELOPMENT_GUIDELINES.md` to `docs/discovery/DEVELOPER_GUIDELINES.md`; write full `README.md`.
- **Affected Files:** `AGENTS.md`, `docs/brd/STATUS.md`, `docs/discovery/APPLICATION_CONTEXT.md`, `docs/discovery/DEVELOPER_GUIDELINES.md`, `README.md`, `1/plan/` (removed).

---

## D7 — Group C: Unify governance standards, create `docs/adr/`, retire `#[audit_trail]`

- **Date:** `2026-12-07`
- **Conflict:** `CODE_QUALITY_STANDARD.md:25` required `docs/adr/` (missing); `DEVELOPER_GUIDELINES.md:41,44-53` required `#[audit_trail]` (non-existent) and per-migration/per-module `README.md`; `AGENTS.md:107` referenced obsolete `backend/migrations/20261119000000_init.sql`; `GEMINI.md` duplicated `AGENTS.md`.
- **Decision:** Create `docs/adr/0001-record-architecture-decisions.md` and `docs/adr/0002-brd-id-scheme-and-audit-handling.md` (migrating D0–D4); replace `#[audit_trail]` with atomic `audit_logs` inserts in `BEGIN..COMMIT`; downgrade per-migration/per-module `README.md` to recommended for new modules only; update `AGENTS.md:107` to reference `backend/src/db/schema.rs` & `backend/src/db/migrations/`; simplify `GEMINI.md` to reference `AGENTS.md`.
- **Affected Files:** `docs/adr/0001-*.md`, `docs/adr/0002-*.md`, `docs/decisions.md`, `DEVELOPER_GUIDELINES.md`, `AGENTS.md`, `GEMINI.md`, `docs/discovery/DEVELOPER_GUIDELINES.md`.

---

## D8 — Group D: Server-derived identity (`ADR-0003`)

- **Date:** `2026-12-07`
- **Conflict:** `.env.example:5` defines `JWT_SECRET`, while `AGENTS.md:82,116` notes historical endpoints accepted client-supplied `created_by`/`actor`.
- **Decision:** Require all `created_by`/`actor` fields to be derived from verified server-side JWT tokens (`auth.rs`), mark current endpoints as not for production use in `AGENTS.md` and `.env.example`, and add `P0-07` to `docs/plan/TASKS.md`.
- **Affected Files:** `docs/adr/0003-server-derived-identity.md`, `AGENTS.md`, `.env.example`, `docs/plan/TASKS.md`.

---

## D9 — Group E: Remove unused dependencies from root placeholder `Cargo.toml`; verify `backend/Cargo.toml`

- **Date:** `2026-12-07`
- **Conflict:** Root placeholder `Cargo.toml` triggered `unused dependency` warnings for `rust_decimal` and `uuid` during `cargo test`; `AGENTS.md` dependency references needed verification against `backend/Cargo.toml`.
- **Decision:** Remove unused `rust_decimal` and `uuid` from root `Cargo.toml` while it remains a temporary placeholder (per D5). Verified `backend/Cargo.toml` contains `axum 0.8`, `rusqlite 0.43`, `thiserror 2.0.21`, `tracing 0.1`, `proptest 1.6`, `rust_decimal 1.43`, `jsonwebtoken 9.3.0`, `ring 0.17`, matching `AGENTS.md`.
- **Affected Files:** `Cargo.toml`, `docs/decisions.md`.

---

## D10 — Group F: Defer missing legal texts and escalate 4 owner business decisions

- **Date:** `2026-12-07`
- **Conflict:** Base `TT 48/2019/TT-BTC`, `Luật BHYT`, implementing Decree for `Luật TNCN 109/2025`, `VPHC` penalty decrees, and text-layer `NQ 353/NQ-CP` (`06/11/2026`) are missing; 4 business scope decisions remain open.
- **Decision:** Mark missing legal texts as `Deferred — cần đính kèm` in `docs/brd/open-items.md` without fabricating content from memory; escalate the 4 business decisions to the owner (Vincent) in `docs/CONFLICT_RESOLUTION.md`.
- **Affected Files:** `docs/brd/open-items.md`, `docs/CONFLICT_RESOLUTION.md`, `docs/decisions.md`.

---

## D11 — Clean Restart from BRD; Archive & Remove Legacy `bd7c642` (`ADR-0004`)

- **Date:** `2026-12-07`
- **Approved by:** Vincent
- **Conflict:** Uncommitted deletion of `backend/` and legacy planning/status docs at `HEAD` (`bd7c642`) was intentional — the project is rebuilding from scratch directly from `docs/brd/`.
- **Decision:** Tag `bd7c642` as `legacy/backend-bd7c642`, remove `backend/`, `docs/plan/`, and the 5 legacy root docs (`ff400ac`), clean all stale references (`c459473`), establish root `Cargo.toml` + 5-layer `src/` skeleton (`658bf36`), and create `docs/ROADMAP.md` (`P0-07` first). Close `A2` as **Won't Fix**.

---

## D12 — Group F1: Fetch & Verify Missing Statutory Texts (`2026-12-07`)

- **Date:** `2026-12-07`
- **Conflict:** Base `TT 48/2019/TT-BTC`, `Luật BHYT`, implementing Decree/Circular for `Luật TNCN 109/2025`, `VPHC` penalty decrees, and text-layer `NQ 353/NQ-CP` (`06/11/2026`) were missing.
- **Decision:** Downloaded official signed PDFs and `phapluat.gov.vn` HTML extracts into `docs/brd/Official_text/` with SHA-256 verification: `QĐ 1760/QĐ-BTC` (confirming `TT 48/2019` + `TT 24/2022` remain in force), `Luật 46/2014/QH13` & `Luật 51/2024/QH15` (text-layer PDF), `NĐ 253/2026/NĐ-CP` & `TT 87/2026/TT-BTC` (implementing `Luật 109/2025`), VPHC decrees (`41/2018`, `102/2021`, `132/2026` incl. Art. 35a AML penalties, `125/2020`, `310/2025`, `291/2026`, `283/2026` replacing `12/2022`, `330/2026`), and generated `NQ-353-NQ-CP_06112026_OCR.txt` locally as OCR reference. Recorded `NOT FOUND` for direct downloadable base text of `TT 48/2019/TT-BTC` and `Luật 25/2008/QH12` without fabrication.
- **Affected Files:** `docs/brd/Official_text/*` (15 new files), `docs/brd/Official_text/INDEX.md`, `docs/brd/legal-impact-F1.md`, `docs/brd/16-audit-report.md`, `docs/brd/open-items.md`, `docs/brd/STATUS.md`, `docs/CONFLICT_RESOLUTION.md`, `docs/decisions.md`.

---

## D13 — Group F2: Accepted Owner Decisions & ADRs (`0005..0008`)

- **Date:** `2026-12-07`
- **Approved by:** Vincent (following Principal CFO review)
- **Conflict:** 4 open business decisions (tax-agent filing signature, SoD approval threshold, Phase 1 functional currency, and `01/07/2027` pilot client selection) risked blocking `P0-07`, `GL`, `CASH`, `TAX`, `CLOSE`, `PRACTICE`, and `MIG`.
- **Decision:** Convert all 4 into `Proposed (Provisional Default)` ADRs with reversible engineering boundaries (`ADR-0005` Option B `READY_TO_SIGN` + `Signer` trait `< 01/03/2027`; `ADR-0006` Option A `approval_threshold = NULL` `< 15/01/2027`; `ADR-0007` Option A `VND` functional currency with multi-currency columns `< 15/01/2027`; `ADR-0008` + `docs/pilot/PILOT_SELECTION.md` `< 01/05/2027`) and create `docs/OWNER_DECISIONS.md` for Vincent.
- **Affected Files:** `docs/adr/0005-tax-agent-filing-signature.md`, `docs/adr/0006-sod-approval-threshold.md`, `docs/adr/0007-phase1-functional-currency.md`, `docs/adr/0008-pilot-client-selection.md`, `docs/pilot/PILOT_SELECTION.md`, `docs/OWNER_DECISIONS.md`, `docs/ROADMAP.md`, `docs/CONFLICT_RESOLUTION.md`, `docs/decisions.md`.

---

## D14 — Standardize Hybrid Architecture (`ADR-0005`, `Proposed` Provisional Default)

- **Date:** `2026-12-07`
- **Decision:** Standardize target architecture as a Rust + Axum 0.8 + `rusqlite` DB-per-client (`{company_id}.db` + `registry.db`) hybrid modular monolith (`docs/adr/0009-hybrid-architecture.md`), replacing JWT (`ADR-0003` / `D1`) with Argon2id + server-side sessions in `registry.db`, adding single-writer `BEGIN IMMEDIATE`, `restore_epoch`, gapless server-assigned voucher numbering, encrypted offline drafts, and command-based Outbox/Inbox sync. *(Note: `0005-tax-agent-filing-signature.md` already uses prefix `0005`; `0009-hybrid-architecture.md` keeps the mandated name and may be renumbered to `0009` later.)*
- **Affected Files:** `docs/adr/0009-hybrid-architecture.md`, `docs/adr/0003-server-derived-identity.md`, `AGENTS.md`, `.env.example`, `DEVELOPER_GUIDELINES.md`, `TESTING_STRATEGY.md`, `README.md`, `docs/architecture/STRUCTURE.md`, `docs/architecture/POC-PLAN.md`, `docs/ROADMAP.md`, `docs/OWNER_DECISIONS.md`, `docs/CONFLICT_RESOLUTION.md`.

---

## D15 — Workspace Layering and Crate Boundaries (`ADR-0010`, `Proposed`)

- **Date:** `2026-12-07`
- **Decision:** Adopt the 6-crate + 2-app virtual workspace (`domain`, `app`, `store-sqlite`, `sync`, `api`, `testkit`, `apps/server`, `apps/tools`) with BRD modules as subfolders inside `domain/` and `app/` instead of crate-per-module (`docs/adr/0010-workspace-layering-and-crate-boundaries.md`, `docs/architecture/STRUCTURE.md`).
- **Affected Files:** `docs/architecture/STRUCTURE.md`, `docs/adr/0010-workspace-layering-and-crate-boundaries.md`, `docs/adr/INDEX.md`, `AGENTS.md`, `README.md`, `docs/decisions.md`.

---

## D16 — MIG scope: no TT 200 conversion; mid-year cutover

- **Date:** `2026-12-08`
- **Decision (Vincent):** Go-live is `2027-07-01` and `TT 99/2025/TT-BTC` has applied since the start of `2026`, so all client books are already under `TT 99/2025` or `TT 133/2016` at cutover.
  1. Close `BR-MIG-003` (`TT 200 → TT 99` conversion) as **Closed – Out of scope (obsolete)** (`ASM-MIG-001`: clients still on `TT 200` must be cleaned up before import; pilot eligibility criterion).
  2. Add mid-year cutover requirements `BR-MIG-006..012` in `docs/brd/15-module-mig.md` (opening balances `2027-06-30`, YTD `2027-01..06`, legacy period close, tie-out, dry-run/atomic/idempotent `batch_id`, parallel run `11/05–25/06/2027`, cutover freeze + `Maker != Checker`).
- **Affected Files:** `docs/brd/15-module-mig.md`, `docs/brd/16-audit-report.md`, `docs/brd/17-citation-audit-final.md`, `docs/brd/01-legal-matrix.md`, `docs/brd/03-module-gl.md`, `docs/brd/12-module-close.md`, `docs/brd/STATUS.md`, `docs/brd/id-map.csv`, `docs/brd/open-items.md`, `docs/specs/TRACEABILITY.csv`, `docs/specs/BRD-READINESS.md`, `docs/specs/BACKLOG.md`, `docs/specs/GLOSSARY.md`, `docs/specs/README.md`, `docs/ROADMAP.md`, `docs/pilot/PILOT_SELECTION.md`, `docs/adr/0008-pilot-client-selection.md`, `docs/CONFLICT_RESOLUTION.md`, `docs/decisions.md`.

---

## D17 — Lock mid-year cutover defaults (`BR-MIG-007/009/011/012`) & `POC-02` headroom

- **Date:** `2026-12-08`
- **Decision:** Lock the 5 operational defaults from `open-items.md` §2 (`Q5–Q8`) and `BR-NFR-016` / `POC-02`:
  1. `BR-MIG-007`: Import `2027-01..06` YTD as **monthly period summaries** (balanced `Migration Voucher`s + `PAY`/`TAX` monthly/quarterly summaries); detailed legacy vouchers remain optional.
  2. `BR-MIG-009`: Enforce strict **`0 VND` unexplained difference** (no tolerance threshold; any legacy rounding quirk is booked as an explicit rounding line in the `Migration Voucher`).
  3. `BR-MIG-011`: **Never promote Rehearsal DB** to production; production DB receives only the final signed `batch_id` at `2027-06-30`.
  4. `BR-MIG-012`: **No re-import after `2027-07` has posted entries**; late H1 documents go through `Late Cut-off Register` in `2027-07` keeping the original document date (and `KHBS` if tax returns change).
  5. `BR-NFR-016` / `POC-02`: Keep **20 concurrent users** as the sole pass/fail gate; **50 users** stays informational headroom only.
- **Affected Files:** `docs/brd/15-module-mig.md`, `docs/brd/14-module-nfr.md`, `docs/brd/open-items.md`, `docs/architecture/POC-PLAN.md`, `docs/specs/TRACEABILITY.csv`, `docs/specs/BRD-READINESS.md`, `docs/decisions.md`.
- **Affected Files:** `docs/adr/0004-clean-restart.md`, `AGENTS.md`, `README.md`, `GEMINI.md`, `.env.example`, `DEVELOPER_GUIDELINES.md`, `docs/ROADMAP.md`, `Cargo.toml`, `src/**`, `docs/discovery/**`, `docs/CONFLICT_RESOLUTION.md`.
