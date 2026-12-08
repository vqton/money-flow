---
name: rust-cargo-dependencies
description: >
  Configure Cargo workspaces (resolver = "3"), workspace.dependencies, feature
  flags, Cargo.lock hygiene, and minimal dependency selection.
---

# Rust Cargo & Dependency Management

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Engineering`

## 1. Objective

Enable AI agents to manage `Cargo.toml` manifests, multi-crate workspaces, feature flags, and third-party dependencies cleanly without version drift, feature bloat, or unnecessary crates.

## 2. When to Use

- Setting up or modifying a root workspace `Cargo.toml` or member `Cargo.toml`.
- Adding, auditing, or pinning crate dependencies and optional features.
- Separating production `[dependencies]` from test-only `[dev-dependencies]`.
- Diagnosing feature unification or workspace build issues.

## 3. Core Concepts

- **Edition 2024 & Resolver v3:** Edition `2024` defaults to `resolver = "3"` (MSRV-aware dependency resolution and clean separation of host/build/dev features).
- **Workspace Inheritance (`[workspace.dependencies]`):** Centralize crate versions and default features in the root `Cargo.toml` and reference them in members via `serde.workspace = true`.
- **Additive Features:** Cargo features must be strictly additive (enabling a feature must never break or remove functionality when unified across workspace members).
- **`Cargo.lock` Policy:** Commit `Cargo.lock` for applications and workspaces containing binaries for reproducible builds.
- **`default-features = false`:** Disable unused default features on heavy crates (e.g., `tokio`, `reqwest`, `serde`) to shrink compile times and attack surface.

## 4. Engineering Principles

- **Minimal Dependencies:** Never add an external crate when `std` already solves the problem cleanly.
- **No Wildcard Versions:** Always specify semver constraints (e.g., `"1.0"`), never `"*"`.
- **Keep Dev Tools Out of `[dependencies]`:** Test harnesses, mocking libs, and property-testing crates belong strictly in `[dev-dependencies]`.
- **Single Source of Truth in Workspaces:** Declare shared versions once in `[workspace.dependencies]` so member crates never drift to incompatible versions.

## 5. Implementation Guidelines

1. Use `resolver = "3"` in virtual workspace `[workspace]` manifests alongside `edition = "2024"` in `[workspace.package]`.
2. Pin shared dependencies in `[workspace.dependencies]` with `default-features = false` and opt into only required features per member crate.
3. Put test-only crates (`proptest`, `tempfile`) under `[dev-dependencies]` or in a dedicated dev-only `testkit` crate.
4. Run `cargo check --workspace --all-targets` and `cargo tree --duplicates` after modifying dependencies.

## 6. Code Examples

### Correct Implementation

```rust
// Pure Rust demonstration of feature-gated or workspace-friendly dependency-free config parsing.
// Corresponding Cargo.toml pattern:
// [workspace]
// resolver = "3"
// members = ["crates/*"]
// [workspace.package]
// edition = "2024"
// [workspace.dependencies]
// thiserror = "2"

/// Zero-dependency manifest metadata model used by build/tooling checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateSpec {
    pub name: String,
    pub edition: u16,
    pub features: Vec<String>,
}

impl CrateSpec {
    pub fn is_edition_2024(&self) -> bool {
        self.edition == 2024
    }

    pub fn has_feature(&self, flag: &str) -> bool {
        self.features.iter().any(|f| f == flag)
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern in Cargo.toml:
// [dependencies]
// proptest = "*"              # Test-only crate in runtime deps + wildcard version!
// tokio = { version = "1", features = ["full"] }  # Kitchen-sink features when only sync/rt needed.
```

### Why Different

Placing `proptest` in `[dependencies]` ships test generators in production binaries, `"*"` breaks reproducibility, and `"full"` pulls dozens of unused transitive crates. Centralizing `[workspace.dependencies]` with minimal features keeps builds fast and auditable.

### Practical Example

```rust
use std::collections::BTreeSet;

/// Verifies that no duplicate crate versions or forbidden wildcard specs exist in a dependency list.
pub fn find_wildcard_deps<'a>(deps: &'a [(&'a str, &'a str)]) -> Vec<&'a str> {
    deps.iter()
        .filter(|(_, ver)| ver.trim() == "*")
        .map(|(name, _)| *name)
        .collect()
}

pub fn unique_crate_names<'a>(deps: &'a [(&'a str, &'a str)]) -> BTreeSet<&'a str> {
    deps.iter().map(|(name, _)| *name).collect()
}
```

## 7. Anti-patterns

- **Wildcard (`"*"`) or Git `main` Dependencies in Production:** Non-reproducible and rejected by crates.io.
- **Non-Additive Features:** Having a feature `no-std` or `disable-auth` that breaks callers when another crate enables the default.
- **`features = ["full"]` Everywhere:** Bloats compile times, binary size, and CVE surface.
- **Duplicated Versions Across Workspace Members:** Causes `E0308` type mismatches when crate A uses `v1` and crate B uses `v2` of the same dependency.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Multi-crate repository | `[workspace]` + `[workspace.dependencies]` | Single `Cargo.lock`, unified versions, shared `target/`. |
| Crate only used in unit/integration tests | `[dev-dependencies]` | Excluded from production builds. |
| Large crate with optional capabilities | `default-features = false` + explicit features | Minimal compile time and attack surface. |
| Small utility needed (5–15 lines) | Write in `std` | Zero transitive dependency cost. |

## 9. Verification

```powershell
cargo check --workspace --all-targets
cargo tree --workspace --duplicates
cargo clippy --workspace --all-targets -- -D warnings
```

## 10. References

- [The Cargo Book — Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [The Cargo Book — Specifying Dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
- [The Cargo Book — Features](https://doc.rust-lang.org/cargo/reference/features.html)
- [The Cargo Book — Dependency Resolution (Resolver v3)](https://doc.rust-lang.org/cargo/reference/resolver.html)

## 11. Related Skills

- `rust-modules-crates` — Structuring library vs. binary crates inside a workspace.
- `rust-security` — Auditing dependencies and minimizing supply-chain surface.
- `rust-clean-architecture` — Enforcing dependency direction across workspace crates.
