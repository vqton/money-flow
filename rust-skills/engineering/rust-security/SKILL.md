---
name: rust-security
description: >
  Write secure Rust by preventing integer overflow/wraparound, validating
  untrusted inputs, avoiding secret leaks in Debug/logs, and enforcing safe parsing.
---

# Rust Security

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Engineering`

## 1. Objective

Enable AI agents to prevent common security vulnerabilities in Rust—including silent integer wraparound in release builds, untrusted input/path traversal, secret leakage in `Debug`/logs, and SQL/command injection.

## 2. When to Use

- Performing arithmetic on user-supplied quantities, balances, indices, or capacities.
- Handling passwords, API tokens, or session secrets in structs and logs.
- Parsing untrusted strings, file paths, or network payloads.
- Constructing database queries or subprocess commands.

## 3. Core Concepts

- **Integer Overflow Behavior:** In debug builds, `+`/`-`/`*` panic on overflow; in `--release` builds, standard integer operators **wrap silently** (two's complement). Always use `checked_add`, `checked_mul`, `saturating_add`, or `try_from` for untrusted/financial math.
- **Secret Hygiene:** Never derive `Debug` on structs holding raw secrets/tokens unless those fields are redacted (`fmt::Debug` manual impl printing `"[REDACTED]"`). Zeroize sensitive buffers when dropping if using dedicated secret types.
- **Parameterized Queries & Command Args:** Never build SQL or shell commands via `format!`; pass bound parameters (`params![...]`) and `Command::arg(...)` arrays.
- **Input & Path Validation:** Reject null bytes, `..` traversal components, and oversized allocations before allocating `Vec::with_capacity(user_len)`.

## 4. Engineering Principles

- **Checked Arithmetic on Untrusted/Critical Numbers:** Never rely on release-mode wrapping; use `checked_*` and return a typed error on overflow.
- **No Secrets in Code, Tests, or Logs:** Never hardcode real keys/passwords or log `Authorization` headers/tokens.
- **Validate at Trust Boundaries:** Parse untrusted bytes/strings into validated newtypes once at the edge; reject malformed inputs early.
- **Least Privilege & Minimal Dependencies:** Audit crate additions and disable unused default features.

## 5. Implementation Guidelines

1. Replace `+`, `-`, `*`, and `as` narrowing casts on untrusted numbers with `.checked_add()`, `.checked_sub()`, `.checked_mul()`, and `TryFrom::try_from`.
2. Implement custom `fmt::Debug` for credential/token structs so `{:?}` logs `[REDACTED]`.
3. Cap allocation sizes (`min(requested, MAX_BATCH)`) before calling `Vec::with_capacity`.
4. Validate relative subpaths by checking `Component::Normal` only (rejecting `ParentDir`, `RootDir`, `Prefix`).

## 6. Code Examples

### Correct Implementation

```rust
use std::fmt;
use std::path::{Component, Path};

/// Credential wrapper that never leaks its secret value through `Debug` or `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiToken(String);

impl ApiToken {
    pub fn new(raw: impl Into<String>) -> Option<Self> {
        let s = raw.into();
        if s.is_empty() { None } else { Some(Self(s)) }
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiToken([REDACTED])")
    }
}

/// Overflow-safe arithmetic for untrusted or critical quantities.
pub fn checked_line_total(qty: u64, unit_price: u64) -> Option<u64> {
    qty.checked_mul(unit_price)
}

/// Rejects path traversal (`..`, absolute roots, prefixes).
pub fn is_safe_relative_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}
```

### Incorrect Implementation

```rust
// Anti-pattern: derives Debug (leaks token in logs!), uses `as` truncating cast,
// and multiplies without overflow checks (wraps silently in `--release`).
#[derive(Debug)]
pub struct BadToken(pub String);

pub fn bad_total(qty: u64, price: u64) -> u32 {
    (qty * price) as u32
}
```

### Why Different

`ApiToken` redacts itself in `{:?}` logs, `checked_line_total` returns `None` instead of silently wrapping in `--release` builds, and `is_safe_relative_path` blocks `../` directory traversal.

### Practical Example

```rust
/// Allocates a bounded buffer safely from an untrusted requested capacity.
pub fn allocate_bounded_buffer(requested: usize, max_allowed: usize) -> Result<Vec<u8>, &'static str> {
    if requested > max_allowed {
        return Err("requested buffer exceeds maximum allowed size");
    }
    Ok(Vec::with_capacity(requested))
}
```

## 7. Anti-patterns

- **Silent Release-Mode Overflow / `as` Narrowing Casts:** `x as u32` silently truncates high bits; use `u32::try_from(x)?`.
- **`#[derive(Debug)]` on Auth/Secret Structs:** Accidentally prints tokens when `tracing::debug!(?req)` or `dbg!` runs.
- **Unbounded `Vec::with_capacity(untrusted_len)`:** Enables trivial DoS/OOM crashes from a single malformed length header.
- **String-Formatted SQL or Shell Commands:** `format!("SELECT ... {user_input}")` opens SQL/shell injection.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Integer conversion between widths | `TryFrom::try_from` | Fails explicitly instead of truncating. |
| Arithmetic on untrusted/financial values | `checked_add` / `checked_mul` | Prevents silent wraparound in `--release`. |
| Struct holds token/password/key | Manual `Debug` printing `[REDACTED]` | Prevents accidental log exposure. |
| User-supplied file path | Allow only `Component::Normal(_)` | Blocks `..` traversal and absolute paths. |

## 9. Verification

```powershell
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Reference — Integer Overflow](https://doc.rust-lang.org/reference/expressions/operator-expr.html#overflow)
- [Rust Secure Code Working Group Guidelines](https://anssi-fr.github.io/rust-guide/)
- [std::path::Component — Rust Standard Library](https://doc.rust-lang.org/std/path/enum.Component.html)

## 11. Related Skills

- `rust-error-handling` — Returning structured validation errors instead of panicking.
- `rust-types-structs-enums` — Using validated newtypes at trust boundaries.
- `rust-unsafe` — Avoiding memory-safety bugs when FFI or raw pointers are unavoidable.
