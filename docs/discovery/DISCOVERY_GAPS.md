# Discovery Gaps & Risks (`money-flow`)

**Discovery Date:** `2026-12-07`

---

## P0 — Critical

1. **Uncommitted Working-Tree Deletion of `backend/` & Root Docs (`CONFLICT`):**
   - `git status --short` shows `backend/` (56 files), `docs/plan/` (7 files), and 5 root docs (`APP_CONTEXT.md`, `DEV_STATUS.md`, `DEV_STATUS.new.md`, `PREREQUISITES.md`, `PROJECT.md`) deleted (`D`) in the working tree, leaving only `src/main.rs` (`Hello, world!`) and `Cargo.toml` (`0` tests).
   - **Clarification needed:** Was this deletion intentional (clean restart from the new BRD) or accidental?
2. **All 13 BRD Modules Unimplemented on Disk:**
   - Modules `GL`, `CASH`, `AP`, `AR`, `INV`, `FA`, `PAY`, `TAX`, `COST`, `CLOSE`, `PRACTICE`, `NFR`, and `MIG` (`docs/brd/03-module-gl.md`..`15-module-mig.md`) have **0** active source files on disk.
3. **Unused Dependencies in Active `Cargo.toml`:**
   - `cargo test` reports unused-dependency warnings for `rust_decimal` and `uuid` in `Cargo.toml:8, 10`.

---

## P1 — High

4. **Missing Base Provision Circular (`TT 48/2019/TT-BTC`):**
   - `docs/brd/Official_text/01-accounting/` contains amending `TT 24/2022/TT-BTC` (`txt`), but lacks the base `TT 48/2019/TT-BTC` text (`docs/brd/16-audit-report.md`).
5. **Auth / Identity Gap Documented in `AGENTS.md:116` vs. `.env.example:5`:**
   - `.env.example:5` defines `JWT_SECRET`, while `AGENTS.md:82, 116` flags that the historical API lacked JWT/mTLS middleware and relied on client-supplied `created_by`/`actor`.
6. **Stale `AGENTS.md` Command & Architecture References (`CONFLICT`):**
   - `AGENTS.md:6-24` states `cargo test --manifest-path backend/Cargo.toml` runs 42 passing tests, which fails on the current working tree because `backend/` is deleted on disk.

---

## P2 — Medium

7. **Remaining Minor Legal Texts Not Yet Attached (`docs/brd/open-items.md`):**
   - `Luật BHYT`, implementing Decree for `Luật TNCN 109/2025/QH15`, `VPHC` administrative penalty decrees, and text-layer `NQ 353/NQ-CP` (`06/11/2026`).
8. **Conflicting Documentation Standards Across Governance Files:**
   - `CODE_QUALITY_STANDARD.md:25` references `docs/adr/` (does not exist).
   - `DEVELOPER_GUIDELINES.md:41, 44-53` mandates `#[audit_trail]` and per-migration/per-module `README.md`, not reflected in `AGENTS.md`.
   - `docs/brd/STATUS.md:21` still carries an outdated note (`none attached -> not found`) despite `16-audit-report.md` having been updated against 42 official texts.
9. **Untracked Duplicate Planning Folder (`1/plan/`):**
   - `1/plan/` holds untracked copies of the 7 `docs/plan/` files marked `D` in git.

---

## P3 — Low

10. **Root `README.md` Minimalist Stub:**
    - `README.md:1` contains only `# money-flow` (contravenes `CODE_QUALITY_STANDARD.md:26`).
11. **Open Business Decisions (`docs/brd/open-items.md:18-20`):**
    - Tax-agent signing vs. client self-submission, SoD materiality thresholds, foreign-currency functional currency in Phase 1 vs. Phase 2, and pilot client list for `01/07/2027` cutover.
