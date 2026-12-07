---
name: rust-macros
description: >
  Use declarative macros (macro_rules!), derive macros, and attribute macros
  safely in Rust while avoiding macro overuse and hygiene pitfalls.
---

# Rust Macros

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective

Enable AI agents to know when macros are genuinely justified over functions/generics, write hygienic `macro_rules!` declarative macros, and use standard `#[derive(...)]` and attribute macros cleanly.

## 2. When to Use

- Removing true syntactic repetition that cannot be expressed with generics or traits (e.g., implementing a trait for multiple primitive integer types, or variadic test tables).
- Using standard `#[derive(Debug, Clone, PartialEq, Eq)]` and ecosystem proc macros.
- Writing a small local `macro_rules!` helper for repetitive `match` arms or test cases.

## 3. Core Concepts

- **Declarative Macros (`macro_rules!`):** Pattern-matching syntax expanders operating on token trees (`expr`, `ident`, `ty`, `pat`, `stmt`, `tt`, `path`, `vis`, `literal`).
- **Macro Hygiene:** Local variables declared inside a `macro_rules!` expansion do not collide with caller variables unless an `ident` is passed in explicitly.
- **Procedural Macros:** Compile-time Rust functions (`derive`, attribute `#[...]`, function-like `foo!(...)`) that must live in a dedicated `proc-macro = true` crate.
- **Path Resolution in Exported Macros:** Exported `#[macro_export]` macros are hoisted to the crate root and expanded at call sites, so they must reference crate items via `$crate::...`.

## 4. Engineering Principles

- **Functions & Generics First:** Never write a macro when an ordinary function, generic, or trait solves the problem.
- **Single Evaluation:** Never evaluate `$expr` arguments more than once inside an expansion; bind to a local `let` inside `{ ... }` if reused.
- **Precedence Safety:** Parenthesize `$expr` fragments (`($val)`) inside operator expressions.
- **Hygiene & Path Qualification:** Always prefix internal paths with `$crate::` inside `#[macro_export]` macros.

## 5. Implementation Guidelines

1. Confirm generics/traits cannot express the pattern (e.g., coherence conflict across primitive types or token generation).
2. Accept optional trailing commas `$(,)?` in repetition arms for ergonomic call sites.
3. Keep macro bodies minimal and document expected input syntax with an example.
4. Prefer `#[derive(...)]` over hand-writing boilerplate trait impls when standard derives match semantics.

## 6. Code Examples

### Correct Implementation

```rust
/// Hygienic declarative macro generating repetitive `From<u8>` / `From<u16>` / `From<u32>` impls
/// where a single generic impl would conflict with blanket `From<T> for T`.
#[derive(Debug, PartialEq, Eq)]
pub struct Wrapper(pub u64);

macro_rules! impl_from_unsigned {
    ($($src:ty),+ $(,)?) => {
        $(
            impl From<$src> for Wrapper {
                fn from(value: $src) -> Self {
                    Self(u64::from(value))
                }
            }
        )+
    };
}

impl_from_unsigned!(u8, u16, u32);

/// Small expression macro parenthesizing `$val` to preserve operator precedence.
macro_rules! checked_double {
    ($val:expr) => {
        ($val).checked_mul(2)
    };
}

pub fn double_sum(a: u32, b: u32) -> Option<u32> {
    checked_double!(a + b)
}
```

### Incorrect Implementation

```rust
// Anti-pattern: macro replacing a simple generic function, plus unparenthesized `$x`
// and double evaluation of `$a` / `$b`.
macro_rules! bad_max {
    ($a:expr, $b:expr) => {
        if $a > $b { $a } else { $b }
    };
}
```

### Why Different

`bad_max!` evaluates `$a` or `$b` twice (breaking side-effecting expressions) and offers no advantage over `std::cmp::max`. The correct implementation uses `macro_rules!` only where generics cannot express multiple non-overlapping `From` impls, and parenthesizes `$val`.

### Practical Example

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tag {
    Alpha,
    Beta,
    Gamma,
}

macro_rules! tag_label {
    ($tag:expr, $($variant:ident => $label:literal),+ $(,)?) => {
        match $tag {
            $(Tag::$variant => $label,)+
        }
    };
}

pub fn label_for(tag: Tag) -> &'static str {
    tag_label!(tag, Alpha => "alpha", Beta => "beta", Gamma => "gamma")
}
```

## 7. Anti-patterns

- **Macro Where a Function Works:** Loses type inference clarity, worsens compiler diagnostics, and risks double evaluation.
- **Double Evaluation of `$expr`:** Expanding `$x` twice runs side-effecting expressions twice; bind `let x = $x;` once inside `{ ... }`.
- **Unparenthesized `$expr`:** Writing `$x * 2` expands `a + b * 2` instead of `(a + b) * 2`.
- **Missing `$crate::` in `#[macro_export]`:** Breaks whenever a caller has not imported internal types/traits into scope.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Logic parameterized over types | Generic fn + trait bounds | Type-checked once, clear errors. |
| Repetitive trait impls for concrete primitives | `macro_rules!` | Avoids blanket-impl coherence conflicts. |
| Standard traits (`Debug`, `Clone`, `PartialEq`) | `#[derive(...)]` | Zero boilerplate, compiler-maintained. |
| Custom syntax or attribute codegen across crates | Proc-macro crate | Full AST access when `macro_rules!` is insufficient. |

## 9. Verification

```powershell
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Programming Language — Ch. 20.5: Macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [Rust by Example — Ch. 17: macro_rules!](https://doc.rust-lang.org/stable/rust-by-example/macros.html)
- [The Rust Reference — Macros By Example](https://doc.rust-lang.org/reference/macros-by-example.html)

## 11. Related Skills

- `rust-traits-generics` — Preferring generics and traits before reaching for macros.
- `rust-modules-crates` — Macro scoping, `#[macro_export]`, and `$crate::` paths.
- `rust-testing-tdd` — Using macros judiciously for parameterized test cases.
