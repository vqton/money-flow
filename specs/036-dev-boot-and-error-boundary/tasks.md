---

description: "Task list for Reliable Local Boot, Root Redirect & Frontend Error Boundary"
---

# Tasks: Reliable Local Boot, Root Redirect & Frontend Error Boundary

**Input**: Design documents from `/specs/036-dev-boot-and-error-boundary/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/dev-boot-api.md`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: User Story 1 — Frontend Root `ErrorBoundary` (Priority: P1)

- [X] T001 [P] [US1] Create `ErrorBoundary` component (`ErrorBoundaryState` per `data-model.md`) with Vietnamese recovery UI and reload action in `frontend/src/components/ErrorBoundary.tsx`
- [X] T002 [P] [US1] Write Vitest DOM tests for `ErrorBoundary` normal render and error recovery fallback in `frontend/src/components/ErrorBoundary.test.tsx`
- [X] T003 [US1] Wrap `<App />` in `<ErrorBoundary>` inside `frontend/src/main.tsx`

---

## Phase 2: User Story 2 — Synchronized Dev Launcher & IPv4 Vite Binding (Priority: P1)

- [X] T004 [P] [US2] Pin `server.host: '127.0.0.1'` in `frontend/vite.config.ts`
- [X] T005 [P] [US2] Update `-Open` readiness loop to wait for both `http://127.0.0.1:8080/health` and `http://127.0.0.1:5173/` (`200 OK`) before opening browser in `start.ps1`

---

## Phase 3: User Story 3 — Backend Root Landing (`GET /`) (Priority: P2)

- [X] T006 [US3] Add `root_landing` (`#[get("/")]`) returning `200 OK` HTML with UI link (`http://localhost:5173`) and register in `configure_routes` + unit test in `src/lib.rs`

---

## Phase 4: Verification & Sync Gate

- [X] T007 Run Rust gate (`cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`) and `.\start.ps1 -CheckOnly`
- [X] T008 Run frontend gate (`cd d:\money-flow\frontend && npm test && npm run build`), `codegraph sync`, mark `tasks.md` `[X]`, and verify live `http://127.0.0.1:8080/` + `http://localhost:5173/`
