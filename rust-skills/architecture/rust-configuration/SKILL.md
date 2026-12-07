---
name: rust-configuration
description: >
  Implement 12-factor typed configuration in Rust using from_env() startup
  loading, fail-fast validation, defaults, and secret-safe Debug formatting.
---

# Rust Configuration (12-Factor)

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Architecture`

## 1. Objective

Enable AI agents to build explicit, fail-fast, 12-factor configuration structs in Rust—validating environment variables once at startup, avoiding hardcoded secrets or connection strings, and never reading `std::env::var` scattered inside business logic.

## 2. When to Use

- Loading server ports, database directories, log filters, or feature flags at startup.
- Validating required environment variables and numeric bounds before starting listeners.
- Writing testable config parsers (`from_lookup`) without mutating process-wide env vars in parallel tests.

## 3. Core Concepts

### General Architecture Principles
- **12-Factor Config:** Store environment-specific config in environment variables, completely separate from compiled code.
- **Fail Fast at Startup:** Validate all required variables, paths, and bounds once during initialization before accepting traffic.
- **No Hardcoded Secrets or URLs:** Never embed production credentials, tokens, or hosts in source code.

### Rust-Specific Implementation Rules
- **Typed `Config` Struct Loaded Once:** Parse strings into strong Rust types (`SocketAddr`, `PathBuf`, `u16`, `Duration`) inside `Config::from_env()`.
- **Inject Lookup Closure for Testability:** Implement `Config::from_lookup<F>(get: F)` taking `impl Fn(&str) -> Option<String>` so unit tests never call `std::env::set_var` (which is `unsafe` in Edition 2024 due to multi-threaded data races!).
- **Redact Secrets in `Debug`:** Never log raw secrets when printing startup configuration.

## 4. Engineering Principles

- **Edition 2024 `set_var` Rule:** Never mutate process env vars (`std::env::set_var`) in tests; pass a closure or `BTreeMap` lookup instead.
- **Centralize Env Reads:** Only `config.rs` (composition root) reads `std::env::var`; inner crates receive `&Config` or specific typed values.
- **Clear Error Messages:** Include the missing/invalid variable name in `ConfigError`, never its secret value.

## 5. Implementation Guidelines

1. Define `pub struct AppConfig` with strongly typed fields.
2. Implement `pub fn from_env() -> Result<Self, ConfigError>` delegating to `Self::from_lookup(|k| std::env::var(k).ok())`.
3. Provide explicit, documented defaults only for non-secret local settings (e.g., `127.0.0.1:3000`); require explicit config for secrets.
4. Implement manual `fmt::Debug` if any field holds a secret/key.

## 6. Code Examples

### Correct Implementation

```rust
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingVar(&'static str),
    InvalidPort(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingVar(name) => write!(f, "missing required env var: {name}"),
            Self::InvalidPort(raw) => write!(f, "invalid PORT value: '{raw}'"),
        }
    }
}

impl std::error::Error for ConfigError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub port: u16,
    pub data_dir: PathBuf,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Testable loader: avoids `std::env::set_var` (unsafe in Edition 2024).
    pub fn from_lookup<F>(get: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let port = match get("APP_PORT") {
            Some(raw) => raw
                .trim()
                .parse::<u16>()
                .map_err(|_| ConfigError::InvalidPort(raw))?,
            None => 3000,
        };
        let data_dir = get("APP_DATA_DIR")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .ok_or(ConfigError::MissingVar("APP_DATA_DIR"))?;

        Ok(Self { port, data_dir })
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern: reading env vars lazily deep inside business logic with silent `.unwrap_or`
// and calling `std::env::set_var` in tests.
pub fn get_port_bad() -> u16 {
    std::env::var("APP_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000) // Silently ignores typos like `APP_PORT=abc`!
}
```

### Why Different

`AppConfig::from_lookup` fails fast on malformed values (`APP_PORT=abc` returns `Err(InvalidPort)` instead of silently falling back to `3000`), requires `APP_DATA_DIR` explicitly, and is 100% testable without `unsafe` `set_var`.

### Practical Example

```rust
use std::collections::BTreeMap;

pub fn load_from_map(entries: &[(&str, &str)]) -> Result<(u16, String), String> {
    let map: BTreeMap<&str, &str> = entries.iter().copied().collect();
    let host = map.get("HOST").copied().unwrap_or("127.0.0.1").to_string();
    let port: u16 = map
        .get("PORT")
        .copied()
        .unwrap_or("8080")
        .parse()
        .map_err(|_| "invalid PORT".to_string())?;
    Ok((port, host))
}
```

## 7. Anti-patterns

- **Silent Fallback on Parse Errors:** `.parse().unwrap_or(default)` hides misconfigured production deployments.
- **Scattered `std::env::var` Calls:** Makes configuration requirements invisible until a rarely used code path executes.
- **`std::env::set_var` in Unit Tests:** Marked `unsafe` in Rust Edition 2024 because mutating global env races with concurrent test threads.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Missing optional non-secret setting | Explicit default | Smooth local dev ergonomics. |
| Present setting with invalid syntax | Return `Err` at startup | Fail fast instead of silent fallback. |
| Unit-testing config parsing | `from_lookup(\|k\| map.get(k))` | Thread-safe, zero `unsafe`, Edition 2024 compliant. |

## 9. Verification

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## 10. References

- [The Twelve-Factor App — III. Config](https://12factor.net/config)
- [Rust Edition Guide 2024 — `std::env::set_var` is `unsafe`](https://doc.rust-lang.org/edition-guide/rust-2024/newly-unsafe-functions.html)

## 11. Related Skills

- `rust-clean-architecture` — Keeping `from_env()` in the composition root.
- `rust-security` — Redacting secrets in `Debug` and avoiding hardcoded credentials.
- `rust-error-handling` — Structured `ConfigError` reporting.
