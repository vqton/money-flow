---
name: rust-domain-driven-design
description: >
  Model domain entities, validated newtype value objects, aggregates, and
  stateless domain invariants in pure Rust ("parse, don't validate").
---

# Rust Domain-Driven Design

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Architecture`

## 1. Objective

Enable AI agents to encode domain invariants into Rust's type system using private-field newtypes, exhaustive state enums, aggregate boundaries, and pure domain services.

## 2. When to Use

- Designing core domain types (IDs, quantities, percentages, codes, state machines).
- Modeling aggregates with invariant-preserving transition methods.
- Eliminating primitive obsession (`String`, `i64`, `bool` flags) in domain APIs.

## 3. Core Concepts

### General Architecture Principles
- **Value Objects:** Immutable, equality-by-value domain concepts that enforce validity at construction time.
- **Entities & Aggregates:** Objects with stable identity whose internal state changes only through aggregate methods enforcing invariants as a unit.
- **Ubiquitous Language:** Type and method names match domain terminology directly.

### Rust-Specific Implementation Rules
- **"Parse, Don't Validate" with Private-Field Newtypes:** Make the inner field private (`pub struct Email(String);`) and expose only a fallible `parse`/`new` constructor returning `Result<Self, DomainError>`. Once constructed, downstream code never re-validates.
- **Illegal States Unrepresentable (`enum`):** Replace `(is_posted: bool, voided_at: Option<i64>)` with `enum RecordStatus { Draft, Posted { at: i64 }, Voided { at: i64, reason: String } }`.
- **Stateless Domain Services:** Functions operating across multiple aggregates accept borrowed slices or maps (`&BTreeMap<K, V>`) with zero repository or connection handles.

## 4. Engineering Principles

- **Type-Safe Domain Boundaries:** Reject raw primitives inside core domain logic; parse at the edge.
- **Immutable Transitions or Controlled `&mut self`:** Keep invariant checks inside aggregate methods rather than exposing `pub` mutable fields.
- **Zero-I/O Domain Models:** Domain structs must never hold DB connections, HTTP clients, or async locks.

## 5. Implementation Guidelines

1. Wrap constrained primitives (`NonEmptyStr`, `PositiveQty`, `BasisPoints`) in tuple structs with private fields and `TryFrom`/`new` constructors.
2. Model lifecycle states as `enum` variants carrying only the data valid in that state.
3. Expose read-only getters (`pub fn as_str(&self) -> &str`) instead of `pub` fields when invariants exist.
4. Keep pure cross-entity calculations in stateless functions taking slices or maps.

## 6. Code Examples

### Correct Implementation

```rust
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainError {
    ZeroQuantity,
    AlreadyFinalized,
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroQuantity => f.write_str("quantity must be greater than zero"),
            Self::AlreadyFinalized => f.write_str("order is already finalized"),
        }
    }
}

impl std::error::Error for DomainError {}

/// Value object: guaranteed non-zero at construction time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PositiveQty(u64);

impl PositiveQty {
    pub fn new(raw: u64) -> Result<Self, DomainError> {
        if raw == 0 {
            return Err(DomainError::ZeroQuantity);
        }
        Ok(Self(raw))
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

/// Aggregate state machine: illegal combinations cannot exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderState {
    Draft { qty: PositiveQty },
    Confirmed { qty: PositiveQty, confirmed_at: i64 },
}

impl OrderState {
    pub fn confirm(self, now_epoch_s: i64) -> Result<Self, DomainError> {
        match self {
            Self::Draft { qty } => Ok(Self::Confirmed {
                qty,
                confirmed_at: now_epoch_s,
            }),
            Self::Confirmed { .. } => Err(DomainError::AlreadyFinalized),
        }
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern: public fields allow `qty = 0` or `is_confirmed = true` with `confirmed_at = None`.
pub struct BadOrder {
    pub qty: u64,
    pub is_confirmed: bool,
    pub confirmed_at: Option<i64>,
}
```

### Why Different

`PositiveQty` guarantees `qty > 0` across the entire codebase without repeated runtime checks, and `OrderState` makes it impossible to have a confirmed order without a `confirmed_at` timestamp.

### Practical Example

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmptyCode(String);

impl NonEmptyCode {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > 32 {
            return None;
        }
        Some(Self(trimmed.to_ascii_uppercase()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
```

## 7. Anti-patterns

- **Primitive Obsession:** Passing `(String, String, i64, bool)` everywhere instead of distinct newtypes (`AccountId`, `CustomerId`).
- **Anemic `pub` Fields on Invariant Types:** Letting callers mutate `order.qty = 0` directly after validation.
- **Boolean Flag Soup:** Multiple `bool` fields (`is_active`, `is_deleted`, `is_locked`) instead of one `enum` state machine.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Primitive has format/range invariant | Private-field newtype + `new`/`parse` | Checked once at boundary. |
| Entity has distinct lifecycle phases | `enum` with phase-specific payloads | Compiler enforces valid state transitions. |
| Cross-aggregate pure calculation | Stateless fn taking `&[T]` / `&BTreeMap` | No DB coupling, trivial to fuzz/test. |

## 9. Verification

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## 10. References

- [Rust API Guidelines — Type Safety](https://rust-lang.github.io/api-guidelines/type-safety.html)
- [Rust by Example — Ch. 14.7: New Type Idiom](https://doc.rust-lang.org/stable/rust-by-example/generics/new_types.html)

## 11. Related Skills

- `rust-types-structs-enums` — Mechanics of newtypes and enums.
- `rust-clean-architecture` — Keeping DDD models pure inside `domain`.
- `rust-pattern-matching` — Exhaustive state transitions on domain enums.
