# ADR-0004: Clean Restart from Verified BRD (`D11`)

**Approved by:** Vincent  
**Date:** `2026-12-07`  
**Status:** Accepted

## Context
`HEAD` (`bd7c642`) contained a legacy `backend/` prototype (plus `docs/plan/` and 5 root docs) that failed to compile (`12` errors in `backend (lib)`, `50` errors in `backend (lib test)`) and predated the complete Vietnamese statutory BRD (`docs/brd/`, 42 verified official texts, Go-live `01/07/2027`).

## Decision
1. Archive `bd7c642` under git tag `legacy/backend-bd7c642` (preserving `backup/pre-resolve-2026-12-07` as well).
2. Permanently remove `backend/`, `docs/plan/`, `APP_CONTEXT.md`, `DEV_STATUS.md`, `DEV_STATUS.new.md`, `PREREQUISITES.md`, and `PROJECT.md` from the active branch (`ff400ac`).
3. Rebuild from the root Rust crate (`Cargo.toml`, `src/`) following the 5-layer clean architecture in [AGENTS.md](../../AGENTS.md) and the dependency-ordered [ROADMAP.md](../ROADMAP.md) (`P0-07` → `GL` → `CASH` → `INV` → `AP` → `AR` → `FA` → `PAY` → `TAX` → `COST` → `CLOSE` → `PRACTICE` → `NFR` → `MIG`).

## Consequences
- `A2` (legacy `backend/` compile/test failures) is closed as **Won't Fix**.
- Root `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` pass cleanly on the new 5-layer skeleton (`658bf36`).
- All new code must enforce server-derived identity ([ADR-0003](0003-server-derived-identity.md)) from Day 1.
