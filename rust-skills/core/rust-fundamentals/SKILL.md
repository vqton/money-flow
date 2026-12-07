---
name: rust-fundamentals
description: >
  Use when writing or reviewing basic Rust syntax, variable bindings, mutability,
  control flow, expressions, functions, attributes, or Edition 2024 idioms.
---

# Rust Fundamentals

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective
Write clear, expression-oriented, immutable-by-default Rust code using Edition 2024 rules.

## 2. When to Use
- Writing new functions, bindings, loops, or conditional expressions.
- Reviewing code for unnecessary `mut`, `return` noise, or `unsafe` attributes.

## 3. Core Concepts
- **Immutable by default:** `let x = 1;` cannot be reassigned unless declared `let mut x = 1;`.
- **Shadowing:** `let x = x.trim();` rebinds the name with a new type or value without mutability.
- **Expression-oriented:** Blocks `{ ... }` and `if`/`match` evaluate to their final expression (omitting `;`).
- **Edition 2024:** `unsafe` attributes (`#[unsafe(no_mangle)]`), `let` chains, and RPIT lifetime capture rules apply on `edition = "2024"`.

## 4. Engineering Principles
- Default to immutable bindings; add `mut` only when in-place mutation is required.
- Prefer expression returns over trailing `return expr;`.
- Keep functions small, single-purpose, and shallowly nested (early returns on guard clauses).

## 5. Implementation Guidelines
1. Declare bindings without `mut` first; add `mut` only if the compiler or algorithm requires mutation.
2. Use shadowing when transforming/parsing an input (`raw -> parsed`) to prevent reusing unvalidated state.
3. Use `#[must_use]` on pure functions returning values that callers should not silently drop.
4. Use explicit types on function signatures and `const`/`static` items; let local variables infer types when clear.

## 6. Code Examples

### Correct Implementation
```rust
#[must_use]
pub fn classify_amount(amount: i64) -> &'static str {
    if amount <= 0 {
        return "non-positive";
    }
    if amount >= 5_000_000 {
        "non-cash-required"
    } else {
        "standard"
    }
}
```

### Incorrect Implementation
```rust
pub fn classify_amount_bad(amount: i64) -> &'static str {
    let mut label = "standard";
    if amount <= 0 {
        label = "non-positive";
    } else if amount >= 5000000 {
        label = "non-cash-required";
    }
    return label;
}
```

### Why Different
The correct version uses expression returns, early-return guards, numeric separators (`5_000_000`), and avoids unnecessary `mut` state.

### Practical Example
```rust
pub fn parse_positive_port(raw: &str) -> Result<u16, String> {
    let port: u16 = raw.trim().parse().map_err(|e| format!("bad port: {e}"))?;
    if port == 0 {
        return Err("port must be > 0".to_owned());
    }
    Ok(port)
}
```

## 7. Anti-patterns
- **`mut` everywhere:** Forces readers to track state changes unnecessarily.
- **Unreachable `return` at end of function:** Triggers `clippy::needless_return`.
- **Silent integer narrowing (`as u16`):** Truncates silently; use `u16::try_from(val)`.

## 8. Decision Rules

| Situation | Choice | Rationale |
|---|---|---|
| Transform value type (`&str` -> `u16`) | Shadowing (`let port = ...`) | Prevents using unparsed variable |
| Accumulate in loop | `let mut sum = 0` or `.fold`/`.sum()` | Prefer iterator; `mut` only if imperative loop clearer |
| Integer conversion | `TryFrom` / `try_from` | Avoids silent truncation of `as` |

## 9. Verification
- `cargo check`
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`

## 10. References
- https://doc.rust-lang.org/stable/rust-by-example/variable_bindings.html
- https://doc.rust-lang.org/stable/rust-by-example/expression.html
- https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html
- https://doc.rust-lang.org/clippy/

## 11. Related Skills
- `rust-types-structs-enums`
- `rust-pattern-matching`
- `rust-idiomatic-code`
