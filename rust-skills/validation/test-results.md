# Validation Test Results

**Date:** 2026-12-07  
**Toolchain:** `rustc 1.100.0 (0ef1bc386 2026-11-09)` | Edition `2024` (`stable`)  
**Flags:** `--edition 2024 -D warnings` (`--crate-type lib` for library snippets, `--test` for `#[cfg(test)]` snippets)

---

## Summary

| Check | Scope | Result |
|---|---|---|
| Example compilation | `52` extracted `.rs` files in `validation/examples/` | **52 / 52 PASS (`COMPILE_FAIL=0`)** |
| Unit test execution | `2` `#[cfg(test)]` example binaries (`eng_rust_testing_*.exe`) | **2 / 2 PASS (`TEST_BIN_PASS=2`)** |
| Compiler warnings (`-D warnings`) | All `52` files | **0 warnings** |

---

## Breakdown by Layer

- **Layer 1 (`core/`):** `10` skills (`20` files: `core_rust_*_correct.rs`, `core_rust_*_practical.rs`) — **20/20** compiled cleanly with `0` warnings (`rust-fundamentals`, `rust-ownership-borrowing`, `rust-lifetimes`, `rust-types-structs-enums`, `rust-pattern-matching`, `rust-traits-generics`, `rust-error-handling`, `rust-collections-iterators`, `rust-modules-crates`, `rust-macros`).
- **Layer 2 (`engineering/`):** `8` skills (`16` files: `eng_rust_*_correct.rs`, `eng_rust_*_practical.rs`) — **16/16** compiled cleanly with `0` warnings; both `eng_rust_testing_correct.rs` and `eng_rust_testing_practical.rs` compiled with `--test` and passed execution.
- **Layer 3 (`architecture/`):** `8` skills (`16` files: `arch_rust_*_correct.rs`, `arch_rust_*_practical.rs`) — **16/16** compiled cleanly with `0` warnings.
