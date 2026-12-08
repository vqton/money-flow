---
name: rust-pattern-matching
description: >
  Use when branching on enums, Option, Result, tuples, or slices using match,
  if let, let else, destructuring, and exhaustive arms.
---

# Rust Pattern Matching

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective
Handle every variant explicitly and extract inner values cleanly using Rust's exhaustive pattern matching.

## 2. When to Use
- Branching on `enum`, `Result`, `Option`, or structured tuples.
- Early-returning when an `Option`/`Result` does not match (`let ... else`).

## 3. Core Concepts
- **Exhaustiveness:** `match` must cover every possible value; adding a new enum variant produces a compile error at every unhandled `match`.
- **`if let`:** Concise match for a single variant when others are ignored.
- **`let ... else`:** Binds refutable pattern in outer scope or diverges (`return`, `break`, `continue`).
- **Guards & Bindings:** `x if x > 0` and `@` bindings (`n @ 1..=12`).

## 4. Engineering Principles
- Avoid catch-all `_ =>` on domain enums so new variants trigger compiler checks.
- Use `let Some(x) = opt else { return ...; };` to keep happy paths unindented.
- Destructure structs/tuples directly in `match` arms instead of field indexing.

## 5. Implementation Guidelines
1. Match enums exhaustively without `_ =>` whenever all variants are known.
2. Replace nested `match`/`if let` pyramids with `let ... else` early returns.
3. Use `matches!(val, Pat)` for boolean checks instead of `match val { Pat => true, _ => false }`.

## 6. Code Examples

### Correct Implementation
```rust
pub enum PeriodStatus {
    Open,
    Closed,
}

pub fn can_post(status: PeriodStatus) -> bool {
    match status {
        PeriodStatus::Open => true,
        PeriodStatus::Closed => false,
    }
}
```

### Incorrect Implementation
```rust
pub fn can_post_bad(status: PeriodStatus) -> bool {
    match status {
        PeriodStatus::Open => true,
        _ => false, // Silently swallows future variants like PeriodStatus::Archived.
    }
}
```

### Why Different
Listing every variant without `_` forces the compiler to flag every call site when a new enum variant is added.

### Practical Example
```rust
pub fn extract_bearer(header: Option<&str>) -> Result<&str, &'static str> {
    let Some(raw) = header else {
        return Err("missing authorization header");
    };
    let Some(token) = raw.strip_prefix("Bearer ") else {
        return Err("expected Bearer scheme");
    };
    Ok(token)
}
```

## 7. Anti-patterns
- **Wildcard `_` on domain enums:** Causes silent bugs when enums evolve.
- **`is_some()` followed by `unwrap()`:** Redundant and panics; use `if let` or `let ... else`.
- **Deeply nested `match` blocks:** Flatten with `let ... else` or `?`.

## 8. Decision Rules

| Need | Choice | Rationale |
|---|---|---|
| Handle all variants | Exhaustive `match` | Compile-time safety on enum changes |
| Bind or early-return | `let Pat = expr else { return ...; }` | Shallow nesting |
| Single-variant side effect | `if let Pat = expr` | Concise |
| Boolean variant check | `matches!(expr, Pat)` | Clear, zero boilerplate |

## 9. Verification
- `cargo check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`

## 10. References
- https://doc.rust-lang.org/stable/rust-by-example/flow_control/match.html
- https://doc.rust-lang.org/book/ch06-02-match.html
- https://doc.rust-lang.org/book/ch18-00-patterns.html

## 11. Related Skills
- `rust-types-structs-enums`
- `rust-error-handling`
- `rust-idiomatic-code`
