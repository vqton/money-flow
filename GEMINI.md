Read and follow [AGENTS.md](AGENTS.md) at the repository root as the single source of truth for all codebase invariants, architecture layers, financial safety rules, and verification commands.

## Operational Notes (Windows / PowerShell)
- Execute `cargo` commands with `--manifest-path backend/Cargo.toml` on Windows PowerShell.
- Toolchain binaries reside in `D:\rust\cargo\bin`.
- Use `read_file` with explicit `StartLine`/`EndLine` ranges for targeted inspection, and `codegraph_explore` when `.codegraph/` is present.
