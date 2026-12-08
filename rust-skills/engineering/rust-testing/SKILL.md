---
name: rust-testing
description: >
  Implement TDD (Red-Green-Refactor), unit tests, integration tests, doc tests,
  and deterministic test isolation in Rust with cargo test.
---

# Rust Testing & TDD

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Engineering`

## 1. Objective

Enable AI agents to practice Red-Green-Refactor TDD in Rust, structure unit tests (`#[cfg(test)]`), integration tests (`tests/`), and doc tests cleanly, and keep tests deterministic and isolated.

## 2. When to Use

- Implementing any new domain rule, invariant, parser, or bug fix (write failing test first).
- Structuring unit tests alongside private module internals vs. public integration tests in `tests/`.
- Testing error variants, panics (`#[should_panic(expected = "...")]`), and boundary conditions.

## 3. Core Concepts

- **Unit Tests (`#[cfg(test)] mod tests`):** Live in the same file as the code under test; compiled only under `cargo test`; can test private helpers via `use super::*;`.
- **Integration Tests (`tests/*.rs`):** Each file in `tests/` is compiled as an independent external crate that tests only the `pub` API of `lib.rs`.
- **Doc Tests:** `///` fenced Rust code blocks run automatically under `cargo test`, guaranteeing documentation examples stay compilable.
- **TDD Cycle (Red-Green-Refactor):**
  1. Write a failing test encoding the exact requirement (`cargo test` fails).
  2. Implement the minimal code to pass (`cargo test` passes).
  3. Refactor for clarity/duplication while keeping tests green.

## 4. Engineering Principles

- **Test-First Discipline:** Write the failing test before writing production logic for bug fixes and new features.
- **Explicit Assertions:** Use `assert_eq!`, `assert_ne!`, or `matches!` with descriptive context rather than bare `assert!(res.is_ok())` when exact error/value matters.
- **Deterministic & Isolated Tests:** Never depend on wall-clock time, network, shared mutable globals, or fixed temp file paths; inject clocks/temp dirs per test.
- **`#[should_panic(expected = "...")]`:** Always specify `expected = "..."` so tests do not pass due to an unrelated panic.

## 5. Implementation Guidelines

1. Put fast, focused unit tests inside `#[cfg(test)] mod tests` at the bottom of the module.
2. Put end-to-end public API tests in `tests/<feature>_tests.rs`.
3. Return `Result<(), Box<dyn std::error::Error>>` from tests when `?` improves readability over `.unwrap()`.
4. Keep shared test helpers inside `tests/common/mod.rs` (not `tests/common.rs`, which Cargo treats as a test binary).

## 6. Code Examples

### Correct Implementation

```rust
pub fn divide_checked(numerator: i64, denominator: i64) -> Option<i64> {
    if denominator == 0 {
        None
    } else {
        numerator.checked_div(denominator)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divides_evenly() {
        assert_eq!(divide_checked(42, 6), Some(7));
    }

    #[test]
    fn returns_none_on_zero_denominator() {
        assert_eq!(divide_checked(10, 0), None);
    }

    #[test]
    fn returns_none_on_signed_overflow() {
        assert_eq!(divide_checked(i64::MIN, -1), None);
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern: shared global mutable state makes parallel `cargo test` runs flaky,
// and bare `#[should_panic]` without `expected` masks unexpected panics.
static mut COUNTER: usize = 0;

#[test]
#[should_panic]
fn flaky_test() {
    unsafe { COUNTER += 1; }
    panic!("something else failed");
}
```

### Why Different

The correct implementation tests pure functions with isolated inputs covering happy path, zero divisor, and `i64::MIN / -1` overflow—safe under parallel `cargo test` execution.

### Practical Example

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum ParseRangeError {
    MissingSeparator,
    InvalidBound,
    InvertedBounds { start: u32, end: u32 },
}

pub fn parse_inclusive_range(raw: &str) -> Result<(u32, u32), ParseRangeError> {
    let (lhs, rhs) = raw
        .split_once("..")
        .ok_or(ParseRangeError::MissingSeparator)?;
    let start: u32 = lhs.trim().parse().map_err(|_| ParseRangeError::InvalidBound)?;
    let end: u32 = rhs.trim().parse().map_err(|_| ParseRangeError::InvalidBound)?;
    if start > end {
        return Err(ParseRangeError::InvertedBounds { start, end });
    }
    Ok((start, end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_range() -> Result<(), Box<dyn std::error::Error>> {
        let bounds = parse_inclusive_range("10..20").map_err(|e| format!("{e:?}"))?;
        assert_eq!(bounds, (10, 20));
        Ok(())
    }

    #[test]
    fn rejects_inverted_bounds() {
        assert_eq!(
            parse_inclusive_range("20..10"),
            Err(ParseRangeError::InvertedBounds { start: 20, end: 10 })
        );
    }
}
```

## 7. Anti-patterns

- **Testing Implementation Details Over Behavior:** Asserting on private string formatting instead of structured error variants or domain outcomes.
- **Shared Mutable Globals / Fixed File Paths:** `cargo test` runs tests concurrently across threads; shared state causes intermittent CI failures.
- **Bare `#[should_panic]`:** Passes even if the test panics for the wrong reason (e.g., index out of bounds).
- **`tests/common.rs` Helper File:** Cargo compiles top-level `tests/*.rs` as separate test crates; put shared helpers in `tests/common/mod.rs`.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Testing private helper or module invariant | `#[cfg(test)] mod tests` | Direct access without widening `pub` API. |
| Testing public crate contract end-to-end | `tests/*.rs` | Enforces real external caller perspective. |
| Verifying algebraic/invariant properties | Property-based testing (`proptest`) | Covers edge cases humans miss. |
| Test needs `?` ergonomics | `fn test_x() -> Result<(), Box<dyn Error>>` | Clean failure output without `.unwrap()` noise. |

## 9. Verification

```powershell
cargo test --workspace
cargo test --doc
cargo clippy --all-targets -- -D warnings
```

## 10. References

- [The Rust Programming Language — Ch. 11: Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Rust by Example — Ch. 21: Testing](https://doc.rust-lang.org/stable/rust-by-example/testing.html)
- [The Cargo Book — Tests Target](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#tests)

## 11. Related Skills

- `rust-error-handling` — Designing structured error enums that tests can match precisely.
- `rust-documentation` — Writing doc tests that `cargo test --doc` verifies.
- `rust-modules-crates` — Keeping `lib.rs` testable from `tests/`.
