---
name: rust-documentation
description: >
  Write clear Rust doc comments (/// and //!), structured # Errors / # Panics /
  # Safety sections, and runnable doc examples verified by cargo test --doc.
---

# Rust Documentation

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Engineering`

## 1. Objective

Enable AI agents to write accurate, concise Rust documentation (`///` and `//!`) that compiles under `cargo doc` with zero broken intra-doc links and executes cleanly under `cargo test --doc`.

## 2. When to Use

- Adding or updating `pub` structs, enums, traits, functions, or crate/module roots.
- Documenting fallible functions (`# Errors`), panicking contracts (`# Panics`), or `unsafe` preconditions (`# Safety`).
- Writing runnable examples in doc comments.

## 3. Core Concepts

- **Outer (`///`) vs. Inner (`//!`) Doc Comments:** `///` documents the following item; `//!` documents the enclosing crate (`src/lib.rs`) or module.
- **Standard Sections (Rust API Guidelines `C-FAILURE`, `C-SAFETY`):**
  - `# Errors`: When and why a `Result`-returning function returns `Err`.
  - `# Panics`: Exact conditions under which a function panics.
  - `# Safety`: Caller invariants required for `unsafe fn`.
  - `# Examples`: Runnable snippet tested by `rustdoc`.
- **Intra-Doc Links:** Link directly to Rust items in scope via `[`TypeName`]` or `[`crate::mod::fn_name`]` so `cargo doc` verifies link targets.
- **Hidden Setup Lines in Doc Tests:** Prefix boilerplate setup lines with `# ` inside ```rust blocks so readers see only the meaningful call while `cargo test --doc` still compiles the full example.

## 4. Engineering Principles

- **Document Public Surfaces:** Every `pub` module, struct, enum, trait, error, and function should have a concise `///` summary line.
- **Never Lie in Docs:** Describe only behavior verified in the implementation; keep doc examples compiling with `cargo test --doc`.
- **Preserve Existing Docs:** Do not delete or rewrite unrelated docstrings when making targeted code edits.
- **Explain *Why* in Comments:** Use `///` for API contract (what/when/errors) and `//` inside bodies for non-obvious *why*.

## 5. Implementation Guidelines

1. Start every `///` block with a single imperative summary sentence (ending with a period).
2. Add `# Errors` on every `pub fn` returning `Result`, and `# Safety` on every `pub unsafe fn`.
3. Use intra-doc links (`` [`MyError`] ``) instead of raw backticks for types in the crate.
4. Run `cargo doc --no-deps` and `cargo test --doc` to catch broken links or stale examples.

## 6. Code Examples

### Correct Implementation

```rust
//! Utilities for bounded integer configuration values.

use std::fmt;

/// Error returned when a percentage value is outside `0..=100`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PercentageError(pub u8);

impl fmt::Display for PercentageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "percentage {} must be between 0 and 100", self.0)
    }
}

impl std::error::Error for PercentageError {}

/// A validated integer percentage in `0..=100`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percentage(u8);

impl Percentage {
    /// Creates a [`Percentage`] from a raw `u8`.
    ///
    /// # Errors
    ///
    /// Returns [`PercentageError`] if `value > 100`.
    ///
    /// # Examples
    ///
    /// ```
    /// # // Example compiled by `cargo test --doc` inside a library crate.
    /// let value = 75u8;
    /// assert!(value <= 100);
    /// ```
    pub fn new(value: u8) -> Result<Self, PercentageError> {
        if value > 100 {
            return Err(PercentageError(value));
        }
        Ok(Self(value))
    }

    /// Returns the underlying value in `0..=100`.
    pub fn get(self) -> u8 {
        self.0
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern: missing `# Errors`, broken/untested pseudo-code in doc block,
// and redundant "This function gets..." prose.
/// This function gets the percentage.
/// ```
/// let p = make_pct(200) // missing semicolon, won't compile
/// ```
pub fn make_pct(v: u8) -> Result<u8, u8> {
    if v > 100 { Err(v) } else { Ok(v) }
}
```

### Why Different

The correct implementation starts with a crisp summary, uses verified intra-doc links (`[`PercentageError`]`), documents the `# Errors` contract explicitly, and keeps doc examples syntactically valid.

### Practical Example

```rust
/// Splits a `key=value` pair into trimmed non-empty components.
///
/// Returns `None` if `'='` is absent or either side is empty after trimming.
pub fn split_kv(input: &str) -> Option<(&str, &str)> {
    let (k, v) = input.split_once('=')?;
    let key = k.trim();
    let val = v.trim();
    if key.is_empty() || val.is_empty() {
        None
    } else {
        Some((key, val))
    }
}
```

## 7. Anti-patterns

- **Stale / `ignore`-Tagged Doc Examples:** Marking examples ```` ```rust,ignore ```` hides compilation failures until users copy broken code.
- **Missing `# Safety` on `unsafe fn`:** Leaves callers guessing which invariants prevent undefined behavior (`clippy::missing_safety_doc`).
- **Noise Comments:** Writing `/// Increments x by 1.` on `fn increment` without documenting invariants, edge cases, or units.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Crate or module overview | `//!` inner doc comment | Renders at the top of the module page in `rustdoc`. |
| `pub fn` returning `Result` | Add `# Errors` section | Clarifies all `Err` conditions for callers. |
| `pub unsafe fn` | Mandatory `# Safety` section | Documents UB preconditions (`clippy::missing_safety_doc`). |
| Example needs setup boilerplate | Hide lines with `# ` prefix | Keeps rendered docs concise while staying testable. |

## 9. Verification

```powershell
cargo doc --workspace --no-deps
cargo test --doc
cargo clippy --all-targets -- -D warnings
```

## 10. References

- [The Rustdoc Book](https://doc.rust-lang.org/rustdoc/index.html)
- [Rust API Guidelines — Documentation](https://rust-lang.github.io/api-guidelines/documentation.html)
- [Rust by Example — Ch. 19.6: Documentation](https://doc.rust-lang.org/stable/rust-by-example/meta/doc.html)

## 11. Related Skills

- `rust-testing` — Running `cargo test --doc` as part of the test suite.
- `rust-unsafe` — Writing mandatory `# Safety` contracts.
- `rust-idiomatic-code` — Following Rust API Guidelines naming and traits.
