---
name: rust-error-handling
description: >
  Implement recoverable and unrecoverable error handling in Rust using Result,
  Option, the ? operator, custom error enums, and std::error::Error.
---

# Rust Error Handling

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective

Enable AI agents to distinguish recoverable failures (`Result<T, E>`, `Option<T>`) from unrecoverable bugs (`panic!`), propagate errors cleanly with `?`, and design structured error types that preserve context without panicking in production paths.

## 2. When to Use

- Designing fallible functions, parsers, I/O boundaries, or validation routines.
- Defining library or application error enums with `std::error::Error` and `From` conversions.
- Converting between `Option<T>` and `Result<T, E>` (`ok_or`, `ok_or_else`).
- Deciding when `panic!` / `unreachable!()` is appropriate versus returning `Err`.

## 3. Core Concepts

- **`Result<T, E>` for Recoverable Errors:** Functions that can fail due to bad input, missing resources, or external state return `Result<T, E>`.
- **`Option<T>` for Absence:** Absence is not necessarily an error; use `Option<T>` when a value may legitimately be absent, and convert to `Result` with `.ok_or_else(...)` at error boundaries.
- **The `?` Operator:** Unwraps `Ok(v)` / `Some(v)` or returns `Err(From::from(e))` / `None` early from the enclosing function.
- **Error Trait (`std::error::Error`):** Requires `Debug + Display`; `source()` exposes the underlying cause chain without losing structured variants.
- **`panic!` for Contract / Bug Violations:** Reserved for unrecoverable invariants, test assertions, or `main` startup failures—never for expected user/network/file errors.

## 4. Engineering Principles

- **No Unjustified Panics:** Never use `.unwrap()` or `.expect()` in non-test production code unless an invariant makes failure provably impossible—and document why with a comment.
- **Never Swallow Errors:** Avoid `let _ = fallible_call();` without an explicit rationale.
- **Structured Library Errors:** Return typed `enum` errors implementing `std::error::Error + Send + Sync + 'static` rather than `String`.
- **Lazy Error Construction:** Prefer `.ok_or_else(|| ...)` over `.ok_or(...)` whenever constructing the error allocates.

## 5. Implementation Guidelines

1. Model each distinct failure mode as an enum variant carrying relevant context (never raw `String` for everything).
2. Implement `fmt::Display`, `std::error::Error` (with `source()` for wrapped errors), and `From<Inner>` for seamless `?` propagation.
3. Convert `Option<T>` into `Result<T, E>` at the boundary using `.ok_or(Variant)` or `.ok_or_else(|| Variant(...))`.
4. Reserve `Box<dyn Error>` (or application-level `anyhow`) for top-level binaries/CLIs, not reusable library APIs.

## 6. Code Examples

### Correct Implementation

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    EmptyInput,
    InvalidPort(ParseIntError),
    PortOutOfRange(u32),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "port configuration is empty"),
            Self::InvalidPort(err) => write!(f, "invalid port integer: {err}"),
            Self::PortOutOfRange(port) => write!(f, "port {port} out of valid range 1..=65535"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidPort(err) => Some(err),
            Self::EmptyInput | Self::PortOutOfRange(_) => None,
        }
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(err: ParseIntError) -> Self {
        Self::InvalidPort(err)
    }
}

pub fn parse_port(raw: &str) -> Result<u16, ConfigError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ConfigError::EmptyInput);
    }
    let parsed: u32 = trimmed.parse()?;
    u16::try_from(parsed)
        .ok()
        .filter(|&p| p > 0)
        .ok_or(ConfigError::PortOutOfRange(parsed))
}
```

### Incorrect Implementation

```rust
// Anti-pattern: panicking on untrusted input and discarding failure context.
pub fn parse_port_bad(raw: &str) -> u16 {
    raw.trim().parse::<u16>().unwrap()
}
```

### Why Different

`parse_port` validates emptiness, propagates `ParseIntError` via `From` + `?`, checks range `1..=65535`, and returns a typed `ConfigError` that callers can match or display without crashing.

### Practical Example

```rust
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum LookupError {
    MissingKey(String),
    InvalidFormat(String),
}

impl fmt::Display for LookupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey(k) => write!(f, "missing required key: {k}"),
            Self::InvalidFormat(msg) => write!(f, "invalid value format: {msg}"),
        }
    }
}

impl std::error::Error for LookupError {}

pub fn extract_positive_u64(pairs: &[(&str, &str)], target: &str) -> Result<u64, LookupError> {
    let (_, raw_val) = pairs
        .iter()
        .find(|(k, _)| *k == target)
        .ok_or_else(|| LookupError::MissingKey(target.to_string()))?;

    let value: u64 = raw_val
        .parse()
        .map_err(|_| LookupError::InvalidFormat(format!("expected u64, got '{raw_val}'")))?;

    if value == 0 {
        return Err(LookupError::InvalidFormat("value must be > 0".to_string()));
    }
    Ok(value)
}
```

## 7. Anti-patterns

- **Production `.unwrap()`:** Calling `.unwrap()` on `parse()`, `File::open()`, or `slice.first()` crashes the process on malformed input.
- **Stringly-Typed Errors (`Result<T, String>`):** Loses error variants, prevents callers from matching on failure causes, and breaks `Error::source()` chains.
- **Catch-All `Box<dyn Error>` in Libraries:** Hides failure modes from library callers.
- **Eager `.ok_or(format!(...))`:** Allocates the `String` even when the `Option` is `Some`; use `.ok_or_else(|| format!(...))`.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Value may legitimately be absent | `Option<T>` | Absence is normal domain state, not a failure. |
| Operation can fail due to input/I/O/state | `Result<T, CustomError>` | Callers can inspect, retry, or map the error. |
| Unrecoverable internal invariant bug | `panic!` / `unreachable!` with comment | Fails fast on programmer error, never on user input. |
| Error construction allocates (`String`) | `.ok_or_else(\|\| ...)` | Avoids allocation on the happy `Some` path. |

## 9. Verification

```powershell
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Programming Language — Ch. 9: Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Rust by Example — Ch. 18: Error Handling](https://doc.rust-lang.org/stable/rust-by-example/error.html)
- [std::result — Rust Standard Library](https://doc.rust-lang.org/std/result/index.html)
- [std::error::Error — Rust Standard Library](https://doc.rust-lang.org/std/error/trait.Error.html)
- [Clippy Lint — unwrap_used](https://rust-lang.github.io/rust-clippy/master/index.html#unwrap_used)

## 11. Related Skills

- `rust-pattern-matching` — Exhaustive matching on `Result` and `Option` variants.
- `rust-traits-generics` — Implementing `From` and `Display` cleanly.
- `rust-testing-tdd` — Testing error variants and `#[should_panic]` contracts.
