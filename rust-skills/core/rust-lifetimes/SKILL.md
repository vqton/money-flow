---
name: rust-lifetimes
description: >
  Use when writing references in structs, resolving lifetime elision errors,
  choosing between borrowed views and owned types, or using 'static.
---

# Rust Lifetimes

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective
Ensure references never outlive their referent using minimal, clear lifetime annotations.

## 2. When to Use
- Defining structs or traits that hold references (`struct View<'a>`).
- Resolving `missing lifetime specifier` or `does not live long enough` errors.

## 3. Core Concepts
- **Elision Rules:** Compiler infers lifetimes on functions with one input lifetime or `&self`/`&mut self`.
- **Named Lifetimes (`'a`):** Relate output reference lifetimes to input reference lifetimes; they never extend how long data lives.
- **`'static`:** Valid for the entire program (e.g. string literals `&'static str`), or an owned type containing no non-`'static` references (`T: 'static`).

## 4. Engineering Principles
- Prefer owned types in domain entities and DTOs unless zero-copy borrowing is measurably needed.
- Rely on lifetime elision whenever valid; annotate explicitly only where required by the compiler or clarity.
- Avoid `T: 'static` bounds on functions unless spawning threads or storing trait objects.

## 5. Implementation Guidelines
1. Start with owned fields (`String`, `Vec<T>`) in long-lived structs; use `'a` views only for short-lived parsers/iterators.
2. When returning a reference derived from two inputs, bind the output lifetime only to the input it actually borrows from (`fn pick<'a>(a: &'a str, _b: &str) -> &'a str`).
3. Use `'_` (anonymous lifetime) in `impl` headers and return types when elided (`impl fmt::Display for Wrapper<'_>`).

## 6. Code Examples

### Correct Implementation
```rust
pub fn first_token<'a>(line: &'a str, _fallback: &str) -> &'a str {
    line.split_whitespace().next().unwrap_or("")
}
```

### Incorrect Implementation
```rust
// Over-constrains both inputs to share 'a unnecessarily.
pub fn first_token_bad<'a>(line: &'a str, _fallback: &'a str) -> &'a str {
    line.split_whitespace().next().unwrap_or("")
}
```

### Why Different
Giving `_fallback` its own anonymous lifetime lets callers pass a temporary `_fallback` that drops immediately while keeping the returned slice alive.

### Practical Example
```rust
pub struct LineSlice<'a> {
    pub account: &'a str,
    pub raw: &'a str,
}

impl<'a> LineSlice<'a> {
    pub fn parse(raw: &'a str) -> Option<Self> {
        let (account, _) = raw.split_once(':')?;
        Some(Self { account: account.trim(), raw })
    }
}
```

## 7. Anti-patterns
- **Tying unrelated inputs to `'a`:** Causes spurious borrow-checker conflicts at call sites.
- **Putting `'a` in domain entities/repositories:** Couples persistence/async boundaries to stack frames.
- **Conflating `T: 'static` with `&'static T`:** `String` satisfies `T: 'static` because it owns its buffer.

## 8. Decision Rules

| Context | Choice | Rationale |
|---|---|---|
| Domain entity / DTO | Owned (`String`, `Vec<T>`) | Simple ownership across layers/async |
| Zero-copy parser / slice view | Borrowed struct `<'a>` | Avoids allocation in hot path |
| Multiple input refs, one returned | Annotate only borrowed input `'a` | Minimal constraint on caller |

## 9. Verification
- `cargo check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`

## 10. References
- https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html
- https://doc.rust-lang.org/stable/rust-by-example/scope/lifetime.html

## 11. Related Skills
- `rust-ownership-borrowing`
- `rust-traits-generics`
- `rust-concurrency`
