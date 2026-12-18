# GEMINI.md — Workspace Operating Rules

Read and follow [AGENTS.md](AGENTS.md) at the repository root as the single source of truth for all codebase invariants, target architecture layers, financial safety rules, and verification commands.

## 1. Environment & Tooling (Windows / PowerShell)
- **Cargo Execution:** Run all `cargo` commands from the repository root (`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`).
- **Toolchain Path:** Rust binaries reside in `D:\rust\cargo\bin`. If `cargo` is missing from the subshell `PATH`, prefix commands with `$env:PATH = "D:\rust\cargo\bin;$env:PATH"`.
- **Code Inspection:** Use `read_file` with explicit `StartLine`/`EndLine` ranges for targeted reads, and `codegraph_explore` (with `projectPath: "d:/money-flow"`) when `.codegraph/` is present. Always run `codegraph sync` after completing tasks.
- **CodeGraph Node PATH:** If `node.exe` is missing from `PATH`, locate it in `$env:APPDATA` / `$env:LOCALAPPDATA` and prepend its directory to `$env:PATH` before running `codegraph sync`.
- **Windows Test Lock:** If `target\debug\server.exe` is running, `cargo test -p server` fails with `os error 5`; stop `server.exe` first or run `cargo test -p store-sqlite -p api`.
- **Worktree Frontend Deps:** In a new git worktree, junction `node_modules` (`cmd /c mklink /J .worktrees\<name>\frontend\node_modules D:\money-flow\frontend\node_modules`) before running `npm test`.

## 2. Workflow & Execution Rules
- **Plan Gate:** Never implement code changes without an approved `/plan`.
- **Finish Before Next:** Complete the active vertical slice (`spec -> domain -> app -> store-sqlite -> api -> test -> codegraph sync -> commit`) before starting the next phase.
- **Backend-First:** Always verify and implement required backend API endpoints and tests before building frontend views that consume them.
- **Proven Packages First:** When a solid, battle-tested crate or package solves an infrastructure problem (e.g., `include_dir` for migration discovery), use it instead of hand-rolled lists.
- **PostgreSQL & SQLx Gate:** Use `sqlx::PgPool` with `$1..$N` bindings, `RETURNING id`, `NUMERIC(18,4)` (`rust_decimal::Decimal`), and `23505` for unique-violation `422` mapping.
- **SQL & Route-to-Test Gate:** Never write raw SQL in `apps/server` (keep all SQL in `crates/store-sqlite` with in-memory migrated DB unit tests). Every new or modified HTTP route in `crates/api` must have a matching integration test in `apps/server/tests/http_smoke.rs`. Never use `CAST(... AS REAL)` for monetary aggregation in SQLite — sum `TEXT` amounts in Rust with `rust_decimal::Decimal`.
- **Schema-to-DTO & Server-Derived UI Roles:** Always verify `migrations/{registry,client}/*.sql` column types (`TEXT` vs `INTEGER`) before writing `rusqlite` `r.get` or DTOs, and cover every `registry.rs` query in `auth_registry.rs`. Never infer roles from `username` in UI — derive `is_system_admin` and tenant roles strictly from `GET /api/v1/auth/me`.
- **Execution Loop (`PLAN → THINK → DO → CHECK → DISTILL → EVOLVE`):** Apply **TDD (`Red → Green → Refactor`)** on every task:
  1. **PLAN:** State ordered steps and scope (backend API first, `frontend/` second).
  2. **THINK:** Inspect existing state/files, apply `karpathy-guidelines` + SOLID, and load matching skills in `.agents/skills/` (`rust-*`, `caveman-commit`, etc.) before editing.
  3. **DO:** Write failing test(s) first (**Red**), make the smallest surgical change to pass (**Green**), then refactor.
  4. **CHECK:** Run targeted checks (`cargo check -p <crate>`, `cargo test -p <crate>`) first, then the final sequential gate (`cargo fmt --check`, `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`).
  5. **DISTILL:** Report only directly observed outputs/paths, update specs/docs when contracts change, and capture reusable lessons via `/learn`.
- **Post-Implementation Review Gate:** Always run `/requesting-code-review` when implementation is done (before `git sync`).
- **Resolve-Before-Sync Gate:** Never run `git sync` while `/requesting-code-review` findings remain open; resolve all issues and re-verify (`cargo fmt --all --check` for Rust, `npm test && npm run build` for `frontend/`) first.
- **No Silent Sample Fallback:** Never fall back to hardcoded `SAMPLE_*` arrays on `useQuery` failure; display an error `Alert` and default to `[]`.
- **Idempotent PG Tests:** Clean up synthetic test markers before inserting in `#[ignore]`d PostgreSQL integration tests so repeated runs pass.
- **README Sync:** Update `README.md` when a new phase is completed before `git sync`.
- **Client DB Pool & Status Gate:** Cache per-client `MySqlPool` instances (double-checked write lock) and enforce `status == "ACTIVE"` in `ActiveClient::resolve` for all `/api/v1/accounting/*` endpoints.

## 3. Domain, Data & Statutory Rules
- **Statutory Vocabulary:** Use **Vietnamese Accounting Law 88/2015/QH13** and **Circular 99/2025/TT-BTC** as the single source of truth for all Vietnamese accounting labels.
- **Statutory & Domain Nature:** Strictly follow the legal and economic nature of entities under Law 88/2015/QH13 & Circular 99/2025/TT-BTC. Never merge distinct statutory entities (e.g., Customer / Vendor / Employee, or Currency/FX vs. Tax) into a single UI or data shortcut.
- **Company PK & Address:** `CompanyId` primary key is the Tax Code (`MST`), never a UUID. Vietnamese addresses use two levels (`Province/City` + `Ward/Commune, Street, House No.`).
- **Simple PKs:** Use `INTEGER PRIMARY KEY AUTOINCREMENT` for internal table primary keys; avoid UUIDs where not required for distributed sync.
- **Domain Naming:** Name files and modules after their domain/responsibility (e.g., `module_repos.rs`), never roadmap phase numbers (e.g., `p4_p8_*`).
- **Layer 1 vs Layer 3 & UI Separation:** Keep immutable Layer 1 system definitions in `registry.db` (never mix into a single catch-all DataGrid—separate by category like FAO). Client-editable master data (e.g., custom UOMs) belongs in Layer 3 (`{company_id}.db` / `Danh mục` Hub).

## 4. Frontend & UI Standards
- **Design System:** Style with Tailwind CSS v4 Slate/Indigo (`#f8fafc`, `#4f46e5`, `Be Vietnam Pro`, `lucide-svelte`, `DataGrid`/`EntryForm`). Never mark a gap closed with frontend-only `$state` stubs.
- **Frontend Verification Gate:** Run `npm test` (Vitest) + `npm run build` (`tsc -b && vite build`) in `frontend/` after any `frontend/src/` change. Always call `queryClient.clear()` on client switch and logout.
- **Vitest DOM Behavioral Testing:** Never write superficial `typeof Component === 'function'` tests; use `react-dom/server` (`renderToStaticMarkup`) + `vi.mock('@tanstack/react-query')` to assert loading, success, empty, and error DOM states.

## 5. Skills & Communication
- **Communication:** Keep **caveman** (`full`) mode active in chat using [caveman](.agents/skills/caveman/SKILL.md), and format commit messages using [caveman-commit](.agents/skills/caveman-commit/SKILL.md) (use normal prose inside code, docs, and specs).
- **Visuals:** Always use Mermaid diagrams (`flowchart TD/LR`) when explaining flows, page maps, or user journeys.
- **Workspace Skills (`.agents/skills/`):**
  - *Core:* `karpathy-guidelines`, `rust-*`, `caveman` (`/caveman [lite|full|ultra|off]`), `/caveman-commit`, `/caveman-compress <file>`, `caveman-explore`, `/caveman-review`.
  - *Superpowers:* `systematic-debugging` (root-cause fix for test/CI/SQLite failures), `finishing-a-development-branch` (pre-merge gate).
- **Skill Hygiene:** Keep `rust-*` skills in `C:\Users\QuangTon\.gemini\config\skills\rust-skills\` linked via git-ignored `.agents/skills/rust-*` junctions. **Never** remove or modify Oracle/APEX skills (`apex`, `db`, `fusion`, `graal`, `oci`) in `~/.gemini/`, `~/.claude/`, or `~/.codex/`.
