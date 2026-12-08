---
name: rust-traits-generics
description: >
  Design and implement zero-cost abstractions with Rust traits, generics,
  associated types, trait bounds, and dynamic dispatch (dyn Trait).
---

# Rust Traits & Generics

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective

Enable AI agents to design idiomatic, reusable Rust abstractions using generics, traits, associated types, blanket implementations, and `dyn Trait` dynamic dispatch without unnecessary boxing or over-abstraction.

## 2. When to Use

- Parameterizing functions, structs, or enums over multiple concrete types.
- Defining shared behavior contracts across unrelated types.
- Choosing between static dispatch (`impl Trait` / `<T: Bound>`) and dynamic dispatch (`&dyn Trait` / `Box<dyn Trait>`).
- Implementing standard conversion, formatting, or comparison traits (`From`, `TryFrom`, `Display`, `PartialEq`, `Eq`, `Hash`).

## 3. Core Concepts

- **Monomorphization (Static Dispatch):** Generic functions `<T: Trait>` and `impl Trait` parameters generate specialized machine code per concrete type at compile time—zero runtime vtable overhead.
- **Dynamic Dispatch (`dyn Trait`):** Erases the concrete type behind a fat pointer (`&dyn Trait`, `Box<dyn Trait>`), trading a single vtable indirection for heterogeneous collections or reduced binary size.
- **Dyn-Compatibility (Object Safety):** A trait is dyn-compatible only if its methods do not return `Self` (unless `where Self: Sized`) and do not have generic type parameters on the method itself.
- **Associated Types vs. Generic Parameters:** Use an associated type (`type Item;`) when there is a single logical output type per `impl Trait for Type`; use a generic trait parameter (`trait From<T>`) when a type can implement the trait multiple times for different inputs.
- **Coherence & Orphan Rule:** You may implement a trait for a type only if either the trait or the type is local to the current crate. Use the Newtype pattern (`struct Wrapper(ForeignType);`) to wrap foreign types safely.

## 4. Engineering Principles

- **Static Dispatch First:** Prefer `impl Trait` or `<T: Bound>` by default; introduce `dyn Trait` only for heterogeneous collections, plugin boundaries, or compile-time/binary-size tradeoffs.
- **Minimal Bounds on Data:** Place trait bounds on `impl` blocks and functions, not on `struct` definitions, unless the struct itself requires the bound (e.g., `Drop` or associated types).
- **Standard Idioms:** Implement `From<T>` rather than `Into<T>` (`Into` comes free via blanket impl).
- **Focused Traits:** Split large traits into cohesive capabilities rather than providing `unimplemented!()` defaults.

## 5. Implementation Guidelines

1. Start with a concrete type; extract a generic or trait only when two or more concrete implementations share a clear contract.
2. Choose associated types (`type Output;`) for single-output traits and generic trait parameters (`trait Convert<T>`) for multi-input conversions.
3. Move multi-bound constraints to a `where` clause for readability.
4. For heterogeneous runtime lists, verify the trait is dyn-compatible and pass `&[&dyn Trait]` or `Vec<Box<dyn Trait>>`.

## 6. Code Examples

### Correct Implementation

```rust
use std::fmt;

/// Domain-agnostic storage contract using an associated type.
pub trait Repository {
    type Item;
    type Error: fmt::Display;

    fn get(&self, id: u64) -> Result<Option<&Self::Item>, Self::Error>;
}

/// Static dispatch via generic bound for zero-cost monomorphization.
pub fn render_item<R>(repo: &R, id: u64) -> String
where
    R: Repository,
    R::Item: fmt::Display,
{
    match repo.get(id) {
        Ok(Some(item)) => format!("found: {item}"),
        Ok(None) => "not found".to_string(),
        Err(err) => format!("error: {err}"),
    }
}

/// Dyn-compatible trait for heterogeneous runtime dispatch.
pub trait Formatter {
    fn format_line(&self, label: &str, value: i64) -> String;
}

pub fn format_all(formatters: &[&dyn Formatter], label: &str, value: i64) -> Vec<String> {
    formatters
        .iter()
        .map(|f| f.format_line(label, value))
        .collect()
}
```

### Incorrect Implementation

```rust
// Anti-pattern: over-constraining the struct forces bounds on every reference/type signature,
// and using Box<dyn ...> when static dispatch or a closed enum works.
pub struct BadCache<K: Eq + std::hash::Hash, V> {
    inner: Vec<(K, V)>,
}
```

### Why Different

The correct implementation keeps data definitions unconstrained and puts bounds only on the functions/`impl` blocks that require them, while separating static dispatch (`Repository`) from dyn-compatible runtime dispatch (`Formatter`).

### Practical Example

```rust
use std::collections::HashMap;
use std::fmt;

pub trait KeyValueStore {
    type Error: fmt::Display;
    fn read(&self, key: &str) -> Result<Option<&str>, Self::Error>;
}

pub struct MemoryStore {
    entries: HashMap<String, String>,
}

impl MemoryStore {
    pub fn new(pairs: impl IntoIterator<Item = (String, String)>) -> Self {
        Self {
            entries: pairs.into_iter().collect(),
        }
    }
}

impl KeyValueStore for MemoryStore {
    type Error = std::convert::Infallible;

    fn read(&self, key: &str) -> Result<Option<&str>, Self::Error> {
        Ok(self.entries.get(key).map(String::as_str))
    }
}

pub fn lookup_or_default<S: KeyValueStore>(store: &S, key: &str, fallback: &str) -> String {
    match store.read(key) {
        Ok(Some(val)) => val.to_string(),
        Ok(None) | Err(_) => fallback.to_string(),
    }
}
```

## 7. Anti-patterns

- **Premature `Box<dyn Trait>`:** Using trait objects when all concrete types are known statically or an `enum` of 2–4 variants would be faster and simpler.
- **Over-constrained `struct` Definitions:** Putting `Eq + Hash` on `struct Cache<K, V>` pollutes every function signature that merely passes `Cache` around.
- **Generic Trait When Associated Type Fits:** Using `trait Iterator<T>` instead of `trait Iterator { type Item; }` forces callers to specify `T` at every call site.
- **Leaky `Deref` Abuse:** Implementing `Deref` to emulate inheritance on non-smart-pointer structs; use composition or explicit accessor methods instead.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Fixed set of variants (2–5 known types) | `enum` + `match` | Exhaustive checking, no heap allocation, no vtable. |
| Extensible behavior, callers know concrete type | Generic `<T: Trait>` / `impl Trait` | Monomorphized zero-cost dispatch. |
| Heterogeneous runtime collection or plugin boundary | `&dyn Trait` / `Box<dyn Trait>` | Single uniform type at runtime. |
| Single output type per `impl` | Associated type `type Item;` | Cleaner caller bounds and type inference. |

## 9. Verification

```powershell
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Programming Language — Ch. 10: Generic Types, Traits, and Lifetimes](https://doc.rust-lang.org/book/ch10-00-generics.html)
- [The Rust Programming Language — Ch. 18.2: Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [Rust by Example — Ch. 14: Generics](https://doc.rust-lang.org/stable/rust-by-example/generics.html)
- [Rust by Example — Ch. 16: Traits](https://doc.rust-lang.org/stable/rust-by-example/trait.html)
- [Rust API Guidelines — Type Safety & Conversions](https://rust-lang.github.io/api-guidelines/type-safety.html)

## 11. Related Skills

- `rust-types-structs-enums` — Defining data types and newtypes that implement traits.
- `rust-lifetimes` — Lifetime bounds (`T: 'a`) on generic types and trait objects (`dyn Trait + 'a`).
- `rust-collections-iterators` — Standard `Iterator` and closure traits (`Fn`, `FnMut`, `FnOnce`).
