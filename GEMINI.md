Read and follow [AGENTS.md](AGENTS.md) at the repository root as the single source of truth for all codebase invariants, target architecture layers, financial safety rules, and verification commands.

## Operational Notes (Windows / PowerShell)
- Execute `cargo` commands from the repository root (`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`).
- Toolchain binaries reside in `D:\rust\cargo\bin` (if `cargo` is not on the subshell `PATH`, prefix `$env:PATH = "D:\rust\cargo\bin;$env:PATH"`).
- **Finish Before Next:** Complete the active vertical slice (`spec -> domain -> app -> store-sqlite -> api -> test -> codegraph sync -> commit`) before starting the next phase.
- **Simple PKs:** Use `INTEGER PRIMARY KEY AUTOINCREMENT` for internal table PKs; avoid UUIDs where not required for distributed sync.
- **Plan Gate:** Never implement code changes without an approved `/plan`.
- **Statutory Vocabulary:** Use **Luật Kế toán 88/2015/QH13 & TT 99/2025/TT-BTC** as the single source of truth for all Vietnamese accounting labels.
- **Company PK & Address:** `CompanyId` PK is Tax Code (`MST`), never UUID; Vietnamese address uses 2 levels (`Tỉnh/TP` + `Phường/Xã, Số nhà, Đường`).
- **Frontend & DoD:** Style with Tailwind CSS v4 Slate/Indigo (`#f8fafc`, `#4f46e5`, `Be Vietnam Pro`, `lucide-svelte`, `DataGrid`/`EntryForm`); never mark a gap closed with frontend-only `$state` stubs.
- **Domain Naming:** Name files and modules after their domain/responsibility (e.g. `module_repos.rs`), never roadmap phase numbers (`p4_p8_*`).
- **Visuals:** Always use Mermaid diagrams (`flowchart TD/LR`) when explaining flows, page maps, or user journeys.
- Use `read_file` with explicit `StartLine`/`EndLine` ranges for targeted inspection, and `codegraph_explore` (passing `projectPath: "d:/money-flow"`) when `.codegraph/` is present (always run `codegraph sync` after completing tasks).
- Workspace skills live in `.agents/skills/` (including `caveman`, `caveman-commit`, `caveman-compress`, `karpathy-guidelines`, and `rust-*` — follow `karpathy-guidelines` as a core coding principle).
- **Skill Hygiene:** Keep `rust-*` skills in `C:\Users\QuangTon\.gemini\config\skills\rust-skills\` linked via git-ignored `.agents/skills/rust-*` junctions; **never** remove or modify Oracle/APEX skills (`apex`, `db`, `fusion`, `graal`, `oci`) in `~/.gemini/`, `~/.claude/`, or `~/.codex/`.
- **Communication:** Always keep **caveman** (`full`) mode active in chat using [caveman](.agents/skills/caveman/SKILL.md), and always format commit messages using [caveman-commit](.agents/skills/caveman-commit/SKILL.md) (write normal prose inside code/docs/specs).
- **Caveman Skills (`.agents/skills/`):** `/caveman [lite|full|ultra|off]` (terse chat), `/caveman-commit` (compressed commits), `/caveman-compress <file>` (compress memory/docs w/ backup), `caveman-explore` (cold-start `path:line` search), `/caveman-review` (1-line-per-finding diff/PR review).
- **Superpowers (non-overlapping):** `systematic-debugging` (root-cause fix for test/CI/SQLite failures), `finishing-a-development-branch` (pre-merge gate).
- **Execution Loop (`Principle → Skill`):** Follow `PLAN → THINK → DO → CHECK → DISTILL ➔ (DONE) ➔ EVOLVE` and **TDD (`Red → Green → Refactor`)** on every task:
  1. **PLAN:** State ordered steps and scope (backend API first, `frontend/` later).
  2. **THINK:** Inspect state/files, apply `karpathy-guidelines` + SOLID, and load matching skills in `.agents/skills/` (`rust-*`, `caveman-commit`, etc.) before editing.
  3. **DO:** Write failing test(s) first (**Red**), then make the smallest surgical change to pass (**Green**), then refactor.
  4. **CHECK:** Run targeted checks (`cargo check -p <crate>`, `cargo test -p <crate>`) first, then final sequential gate (`cargo fmt --check`, `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`).
  5. **DISTILL:** Report only directly observed outputs/paths, update specs/docs when contracts change, and capture reusable lessons via `/learn`.

- **Statutory & Domain Nature:** Strictly follow the legal and economic nature of entities under **Luật Kế toán 88/2015/QH13 & TT 99/2025/TT-BTC**; never merge distinct statutory entities (e.g. Customer/Vendor/Employee, or Currency/FX vs. Tax) into one UI/data shortcut.
- **Proven Packages First:** When a solid, battle-tested crate or package solves an infrastructure problem (e.g. `include_dir` for migration discovery), use it instead of hand-rolled lists.
- **Backend-First ("Không xây nhà từ nóc"):** Always verify and implement required backend API endpoints and tests before building frontend views that consume them.
