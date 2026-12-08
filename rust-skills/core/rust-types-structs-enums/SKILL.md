---
name: rust-types-structs-enums
description: >
  Use when modeling domain concepts with structs, enums, newtypes, and safe
  type conversions (From/Into/TryFrom) instead of primitive obsession.
---

# Rust Types, Structs & Enums

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective
Make invalid states unrepresentable using Rust's algebraic data types, newtypes, and explicit conversions.

## 2. When to Use
- Modeling entities, IDs, state machines, or configuration types.
- Replacing raw `String`/`i64`/`bool` parameters with typed wrappers and enums.

## 3. Core Concepts
- **Structs:** Named-field structs (clarity), tuple structs (newtype wrappers like `CompanyId(Uuid)`), unit structs (markers).
- **Enums:** Tagged unions carrying variant-specific data; compiler enforces exhaustive handling.
- **Conversions:** `From`/`Into` (infallible), `TryFrom`/`TryInto` (fallible, preferred over `as`).

## 4. Engineering Principles
- Wrap domain identifiers and units in newtypes (`CompanyId`, `Money`) to prevent argument-swap bugs.
- Prefer enums over boolean flags (`enum Side { Debit, Credit }` over `is_debit: bool`).
- Implement `From`/`TryFrom` (never implement `Into` directly; blanket impl provides it).

## 5. Implementation Guidelines
1. Use `struct` when a type has all fields simultaneously; use `enum` when a value is one of mutually exclusive states.
2. Keep fields private when invariants must be upheld; expose validated constructors (`new` / `parse`).
3. Derive standard traits where appropriate (`Debug, Clone, PartialEq, Eq`).
4. Never use `as` for narrowing numeric casts; use `TryFrom`.

## 6. Code Examples

### Correct Implementation
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntrySide {
    Debit,
    Credit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountCode(u16);

impl TryFrom<u32> for AccountCode {
    type Error = &'static str;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        let code = u16::try_from(value).map_err(|_| "account code out of u16 range")?;
        if code == 0 {
            return Err("account code must be non-zero");
        }
        Ok(Self(code))
    }
}
```

### Incorrect Implementation
```rust
// Boolean blindness + silent narrowing cast.
pub fn record_bad(is_debit: bool, raw_code: u32) -> u16 {
    let _ = is_debit;
    raw_code as u16
}
```

### Why Different
`EntrySide` documents intent at call sites, and `TryFrom` rejects overflow instead of silently wrapping `raw_code as u16`.

### Practical Example
```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoucherState {
    Draft,
    Posted { official_no: String },
    Voided { reason: String },
}
```

## 7. Anti-patterns
- **Primitive obsession:** Passing `(Uuid, Uuid, String, String)` in the same signature.
- **Boolean flags for modes:** Creates impossible combinations when multiple flags exist.
- **Option-soup structs:** Storing `posted_at: Option<String>, void_reason: Option<String>` when an `enum` models valid state data directly.

## 8. Decision Rules

| Modeling Need | Choice | Rationale |
|---|---|---|
| Mutually exclusive states with data | `enum` | Compiler enforces valid state data |
| Distinct IDs / units with same underlying type | Newtype `struct Id(Uuid)` | Zero-cost compile-time type safety |
| Infallible vs fallible conversion | `From` vs `TryFrom` | Explicit failure handling |

## 9. Verification
- `cargo check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`

## 10. References
- https://doc.rust-lang.org/stable/rust-by-example/custom_types.html
- https://doc.rust-lang.org/stable/rust-by-example/conversion.html
- https://doc.rust-lang.org/book/ch05-00-structs.html
- https://doc.rust-lang.org/book/ch06-00-enums.html

## 11. Related Skills
- `rust-pattern-matching`
- `rust-domain-driven-design`
- `rust-idiomatic-code`
