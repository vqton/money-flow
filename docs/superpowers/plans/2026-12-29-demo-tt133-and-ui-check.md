# Demo TT133 Second Company & UI Check Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Complete Mục #12 (TT133 second demo company passing `demo_gate` alongside TT99) and Mục #13 (live UI verification with demo data, logging findings in `docs/demo/BUGS.md`).

**Architecture:** `src/bin/demo_gate.rs` orchestrates local-only reset of `accounting_demo_control`, `accounting_client_0000000099` (`TT99_2025`), and `accounting_client_0000000133` (`TT133_2016`), runs `scripts/seed_demo.py` twice per company for idempotency, and runs all 17 SQL invariant `CHECKS` on both client DBs. For Mục #13, the `browser` subagent exercises the live React/AntD frontend against the seeded demo server and records any UI bugs in `docs/demo/BUGS.md`.

**Tech Stack:** Rust (`sqlx`, `demo_gate`), Python (`scripts/seed_demo.py`), PostgreSQL, Vite/React (`frontend/`), `browser` subagent.

**Spec:** [LOOP.md](file:///d:/money-flow/docs/demo/LOOP.md)

## Global Constraints
- Local PostgreSQL only (`127.0.0.1`, `localhost`, `::1`); `demo_gate` drops/recreates only `accounting_demo_control`, `accounting_client_0000000099`, and `accounting_client_0000000133` (approved).
- Write business data strictly via HTTP API (`scripts/seed_demo.py`), never direct SQL `INSERT`/`UPDATE`.
- App code edits are forbidden in #12–#13; log any app/UI bugs in `docs/demo/BUGS.md`.
- After Rust edits: `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`.
- 1 backlog item = 1 commit.

## Review Focus
- `TT133_2016` COA differences vs `TT99_2025` (e.g., `6421`/`6422` vs `641`/`642`, `154`, `1122`, `413`, `521`, `338x`) causing HTTP `422`/`500` during `scripts/seed_demo.py`.
- `seed_demo.py` idempotency on second run for `0000000133` (`first == second` snapshot).
- `demo_gate` failing if either company fails any of the 17 `CHECKS`.
- `frontend/` `X-Client-Context` switching between `0000000099` and `0000000133` or empty states on main pages.
- Unrelated `accounting` server leaving port `8099` or `8080` busy on Windows.

---

### Task 1: Mục #12 — Second Demo Company under TT133 (`0000000133`)

**Files:**
- Modify: `src/bin/demo_gate.rs`
- Modify (if TT133 branch needs adjustments): `scripts/seed_demo.py`
- Modify: `docs/demo/PROGRESS.md`, `docs/demo/AS_IS.md`

- [ ] **Step 1: Update `docs/demo/PROGRESS.md` for Mục #12 THINK**
  Mark #12 `IN_PROGRESS` and record `DEMO_MST=0000000133`, `DEMO_REGIME=TT133_2016`, `accounting_client_0000000133`.

- [ ] **Step 2: Update `src/bin/demo_gate.rs` to test both TT99 (`0000000099`) and TT133 (`0000000133`)**
  Define `COMPANIES: &[(&str, &str, &str)] = &[("0000000099", "TT99_2025", "accounting_client_0000000099"), ("0000000133", "TT133_2016", "accounting_client_0000000133")]`; drop both client DBs + `accounting_demo_control`, run `seed_demo.py` twice per company with `DEMO_MST` & `DEMO_REGIME`, verify `first == second` and all 17 `CHECKS` on both DBs.

- [ ] **Step 3: Run `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, and `cargo run --bin demo_gate`**
  Expected: `GATE PASS` for both `0000000099` (`TT99_2025`) and `0000000133` (`TT133_2016`), exit 0. (If `TT133_2016` hits a missing account or branch issue in `seed_demo.py`, fix `scripts/seed_demo.py` or log app bugs in `docs/demo/BUGS.md` per `LOOP.md`.)

- [ ] **Step 4: Record Mục #12 `DONE` in `docs/demo/PROGRESS.md` & `docs/demo/AS_IS.md` and commit**
  ```powershell
  git add src/bin/demo_gate.rs scripts/seed_demo.py docs/demo/PROGRESS.md docs/demo/AS_IS.md
  git commit -m "feat(demo): add TT133 second demo company to demo_gate"
  ```

---

### Task 2: Mục #13 — Live UI Verification with Demo Data

**Files:**
- Modify: `docs/demo/BUGS.md`
- Modify: `docs/demo/PROGRESS.md`, `docs/demo/AS_IS.md`

- [ ] **Step 1: Start demo server (`accounting_demo_control`) + `frontend/` Vite dev server**
  Start `cargo run --bin accounting` with `CONTROL_DATABASE_URL=postgres://dev:123456@127.0.0.1:5432/accounting_demo_control` and `BIND_ADDR=127.0.0.1:8080`, plus `npm run dev` in `frontend/` (`localhost:5173`).

- [ ] **Step 2: Delegate live UI verification to `browser` subagent**
  Log in as `admin_dev` / `DevPass@2026`, select `0000000099`, inspect main pages (Dashboard, Vouchers, Trial Balance, B01-DN, AR/AP, Inventory, Payroll, Assets, Construction/Services, Documents), capture screenshot evidence, and verify data renders without console/HTTP errors.

- [ ] **Step 3: Stop dev servers, log any UI/data issues in `docs/demo/BUGS.md`, update `PROGRESS.md` & `AS_IS.md`, and commit**
  ```powershell
  git add docs/demo/BUGS.md docs/demo/PROGRESS.md docs/demo/AS_IS.md
  git commit -m "docs(demo): verify UI with demo data and record findings"
  ```
