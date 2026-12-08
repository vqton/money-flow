---
name: rust-idiomatic-code
description: >
  Write idiomatic, clippy-clean Rust following the Rust API Guidelines,
  borrowing parameters (&str/&[T]), standard conversions, and zero-cost clarity.
---

# Rust Idiomatic Code

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Engineering`

## 1. Objective

Enable AI agents to write clean, idiomatic Rust that passes `cargo clippy --all-targets -- -D warnings`, follows the Rust API Guidelines, and avoids unnecessary allocations, clones, and boilerplate.

## 2. When to Use

- Reviewing or refactoring Rust functions, structs, and public APIs.
- Resolving Clippy lints (`needless_pass_by_value`, `redundant_clone`, `manual_map`, `uninlined_format_args`).
- Choosing parameter and return types (`&str` vs `&String`, `&[T]` vs `&Vec<T>`, `Option<T>` vs `Result<T, E>`).

## 3. Core Concepts

- **Accept Borrowed Slices in Parameters:** Prefer `&str` over `&String`, `&[T]` over `&Vec<T>`, and `&Path` over `&PathBuf` so callers can pass slices, literals, or owned values without allocating.
- **Standard Traits (`C-COMMON-TRAITS`):** Derive `Debug, Clone, PartialEq, Eq` (and `Hash`, `PartialOrd`, `Ord`, `Default`, `Copy` when appropriate) on public data types; implement `Display` for user-facing formatting.
- **Explicit Conversions:** Implement `From<T>` / `TryFrom<T>` instead of custom `from_x` methods when conversion is canonical; follow `as_` (cheap borrow), `to_` (expensive copy), `into_` (ownership-consuming) naming (`C-CONV`).
- **Iterator & Combinator Clarity:** Use `Option::map`, `and_then`, `unwrap_or_default`, and `Iterator` adapters instead of verbose `match` boilerplate when control flow is linear.

## 4. Engineering Principles

- **Zero Clippy Warnings:** Treat `cargo clippy --all-targets -- -D warnings` as a hard gate.
- **Borrow Before Cloning:** Never `.clone()` to satisfy the borrow checker without verifying why ownership is needed.
- **Small Cohesive Functions:** Keep functions focused with shallow nesting and early returns (`let ... else` or `?`).
- **Standard Library First:** Reuse `std` combinators (`split_once`, `strip_prefix`, `checked_add`, `mem::take`) instead of reimplementing them.

## 5. Implementation Guidelines

1. Change `&String` parameters to `&str` and `&Vec<T>` parameters to `&[T]`.
2. Replace `format!("{}", x)` with inline format args `format!("{x}")` (Edition 2021/2024).
3. Use `Self` inside `impl` blocks for constructors and return types.
4. Derive `Default` when a type has an obvious zero/empty state, and pair `new()` with `Default` when `new()` takes no arguments.

## 6. Code Examples

### Correct Implementation

```rust
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    key: String,
    value: String,
}

impl Tag {
    /// Accepts `&str` rather than `&String` or `String` when normalizing/trimming first.
    pub fn parse(raw: &str) -> Option<Self> {
        let (k, v) = raw.split_once('=')?;
        let key = k.trim();
        let value = v.trim();
        if key.is_empty() || value.is_empty() {
            return None;
        }
        Some(Self {
            key: key.to_string(),
            value: value.to_string(),
        })
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}={}", self.key, self.value)
    }
}

pub fn find_tag<'a>(tags: &'a [Tag], key: &str) -> Option<&'a str> {
    tags.iter()
        .find(|t| t.key() == key)
        .map(Tag::value)
}
```

### Incorrect Implementation

```rust
// Anti-pattern: takes `&Vec<String>` and `&String`, clones unnecessarily, and uses manual indexing.
pub fn find_value_bad(pairs: &Vec<(String, String)>, key: &String) -> Option<String> {
    for i in 0..pairs.len() {
        if &pairs[i].0 == key {
            return Some(pairs[i].1.clone());
        }
    }
    None
}
```

### Why Different

The correct implementation uses `&[Tag]` and `&str` (avoiding heap-backed caller constraints), returns `&'a str` without cloning, uses `split_once` + `?`, and implements `Display` idiomatically.

### Practical Example

```rust
/// Normalizes command-line or config flags by stripping an optional prefix.
pub fn normalize_flags(inputs: &[&str]) -> Vec<String> {
    inputs
        .iter()
        .filter_map(|raw| {
            let trimmed = raw.trim();
            let flag = trimmed.strip_prefix("--").unwrap_or(trimmed);
            (!flag.is_empty()).then(|| flag.to_ascii_lowercase())
        })
        .collect()
}
```

## 7. Anti-patterns

- **`&String` / `&Vec<T>` / `&Box<T>` Parameters:** Forces callers into specific container types and adds double indirection.
- **Shotgun `.clone()`:** Cloning values inside loops to silence borrow-checker errors instead of borrowing or restructuring lifetimes.
- **`match` on `Option` Just to Return `None`:** Use `?` or `.map(...)` / `.and_then(...)`.
- **`to_string()` in Comparisons:** Formatting values just to compare strings instead of comparing typed fields directly.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Function only reads text or slice | `&str` / `&[T]` | Zero-cost, works for owned and borrowed callers. |
| Function always stores an owned `String` | `impl Into<String>` or `String` | Lets caller move an existing `String` without extra copy. |
| Prefix naming for conversions | `as_` / `to_` / `into_` | Matches Rust API Guidelines expectations. |
| No-arg `pub fn new() -> Self` | Also implement `Default` | Satisfies `clippy::new_without_default` and generic `Default` bounds. |

## 9. Verification

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Clippy Documentation & Lint Index](https://doc.rust-lang.org/clippy/)
- [The Rust Programming Language — Ch. 13 & 18](https://doc.rust-lang.org/book/)

## 11. Related Skills

- `rust-ownership-borrowing` — Borrowing rules behind `&str` and `&[T]` signatures.
- `rust-collections-iterators` — Idiomatic iterator chains over manual loops.
- `rust-traits-generics` — Implementing `From`, `Display`, and `Default`.
