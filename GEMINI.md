Read and follow [AGENTS.md](AGENTS.md) at the repository root as the single source of truth for all codebase invariants, target architecture layers, financial safety rules, and verification commands.

## Operational Notes (Windows / PowerShell)
- Execute `cargo` commands from the repository root (`cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`).
- Toolchain binaries reside in `D:\rust\cargo\bin`.
- Use `read_file` with explicit `StartLine`/`EndLine` ranges for targeted inspection, and `codegraph_explore` (passing `projectPath: "d:/money-flow"`) when `.codegraph/` is present (run `codegraph sync` after adding/moving files).
- Workspace skills live in `.agents/skills/` (including `caveman`, `caveman-commit`, `caveman-compress`, and `karpathy-guidelines` — follow `karpathy-guidelines` as a core coding principle).
