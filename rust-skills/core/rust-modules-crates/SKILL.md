---
name: rust-modules-crates
description: >
  Organize Rust codebases with modules, visibility rules (pub, pub(crate),
  pub(super)), workspaces, re-exports, and clean crate boundaries.
---

# Rust Modules, Visibility & Crates

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective

Enable AI agents to structure Rust libraries, binaries, and Cargo workspaces with explicit visibility, clean public APIs, and acyclic module/crate dependencies.

## 2. When to Use

- Splitting a growing `.rs` file into submodules (`foo.rs` + `foo/bar.rs`).
- Choosing between `pub`, `pub(crate)`, `pub(super)`, and private items.
- Designing a crate's public facade in `lib.rs` using `pub use` re-exports.
- Organizing multi-crate Cargo workspaces (`Cargo.toml` `[workspace]`).

## 3. Core Concepts

- **Crate Root:** `src/lib.rs` (library crate) or `src/main.rs` (binary crate) defines the module tree via `mod name;`.
- **Modern Module Layout (2018/2024 Editions):** Prefer `src/foo.rs` paired with `src/foo/bar.rs` over `src/foo/mod.rs` to avoid dozens of identically named `mod.rs` files.
- **Privacy by Default:** Everything is private to its module and descendants unless marked `pub`, `pub(crate)` (crate-internal API), or `pub(super)` (parent module only).
- **Facade & Re-exports:** Use `pub use internal::PublicType;` in `lib.rs` or a parent module so callers do not depend on internal file layout.
- **Workspaces:** A root `Cargo.toml` with `[workspace]` shares `Cargo.lock` and `target/` across member crates while enforcing strict compile-time dependency direction (Cargo forbids cyclic crate dependencies).

## 4. Engineering Principles

- **Least Visibility:** Default to private; expose `pub(crate)` for cross-module internal helpers and `pub` only for intentional crate APIs.
- **Thin Binaries:** Keep `src/main.rs` thin (CLI/config wiring only) and put reusable logic in `src/lib.rs` or library crates so integration tests can import it.
- **Explicit Imports:** Avoid wildcard imports (`use foo::*;`) in production code; import explicit symbols.
- **Clean Import Grouping:** Order `use` statements consistently (`std`, external crates, `crate::` / `super::`).

## 5. Implementation Guidelines

1. Declare submodules in `lib.rs` or `foo.rs` with `mod sub;`.
2. Hide internal structs behind `pub(crate)` and never expose `pub(crate)` types in `pub` function signatures.
3. Re-export stable public types at the module/crate root with `pub use` so internal refactors do not break callers.
4. Split unrelated responsibilities into separate Cargo workspace crates when compile-time dependency enforcement is needed.

## 6. Code Examples

### Correct Implementation

```rust
mod engine {
    /// Internal state hidden from external crate consumers.
    pub(crate) struct InternalConfig {
        pub(crate) max_retries: u8,
    }

    impl InternalConfig {
        pub(crate) fn default_config() -> Self {
            Self { max_retries: 3 }
        }
    }
}

pub mod client {
    use super::engine::InternalConfig;

    /// Public API type; internal `InternalConfig` is not leaked in the signature.
    pub struct Client {
        retries: u8,
    }

    impl Client {
        pub fn new() -> Self {
            let cfg = InternalConfig::default_config();
            Self {
                retries: cfg.max_retries,
            }
        }

        pub fn max_retries(&self) -> u8 {
            self.retries
        }
    }

    impl Default for Client {
        fn default() -> Self {
            Self::new()
        }
    }
}

pub use client::Client;
```

### Incorrect Implementation

```rust
// Anti-pattern: exposing everything `pub` and using wildcard imports.
pub mod leaky {
    pub use std::collections::*;
    pub struct InternalState {
        pub raw_retries: u8,
    }
}
```

### Why Different

The correct implementation restricts `InternalConfig` to `pub(crate)`, encapsulates `Client::retries` behind an accessor, and provides a clean `pub use client::Client;` facade without wildcard namespace pollution.

### Practical Example

```rust
pub mod validation {
    #[derive(Debug, PartialEq, Eq)]
    pub struct ValidatedName(String);

    impl ValidatedName {
        pub fn parse(raw: &str) -> Option<Self> {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(Self(trimmed.to_string()))
            }
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

pub use validation::ValidatedName;

pub fn greet(name: &ValidatedName) -> String {
    format!("hello, {}", name.as_str())
}
```

## 7. Anti-patterns

- **Making Everything `pub`:** Exposes internal invariants, prevents refactoring without breaking callers, and hides the real API surface.
- **Wildcard `use module::*;`:** Pollutes namespace, causes silent shadowing, and makes symbol provenance hard to trace.
- **God `main.rs`:** Putting business logic directly in `main.rs` makes code untestable from `tests/` integration tests.
- **Leaky Internal Types:** Returning a `pub(crate)` struct from a `pub fn` triggers `private_interfaces` / `E0446` errors.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Helper used only inside current module | Private (no `pub`) | Maximum encapsulation. |
| Helper shared across modules in same crate | `pub(crate)` | Refactorable without breaking external API. |
| Stable API exposed to callers/tests | `pub` + `pub use` facade | Decouples public API from file layout. |
| Multi-file module in Edition 2024 | `foo.rs` + `foo/bar.rs` | Avoids multiple `mod.rs` tabs. |

## 9. Verification

```powershell
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Programming Language — Ch. 7: Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [Rust by Example — Ch. 10: Modules](https://doc.rust-lang.org/stable/rust-by-example/mod.html)
- [The Cargo Book — Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [Rust API Guidelines — Predictability & Organization](https://rust-lang.github.io/api-guidelines/predictability.html)

## 11. Related Skills

- `rust-clean-architecture` — Enforcing architectural boundaries across workspace crates.
- `rust-cargo-dependencies` — Managing `Cargo.toml`, features, and workspace dependencies.
- `rust-api-design` — Designing ergonomic `pub` facades and re-exports.
