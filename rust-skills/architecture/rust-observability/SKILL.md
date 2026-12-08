---
name: rust-observability
description: >
  Instrument Rust services with structured tracing spans and events, EnvFilter,
  panic hooks, and zero println!/eprintln! in libraries and servers.
---

# Rust Observability & Structured Logging

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Architecture`

## 1. Objective

Enable AI agents to instrument Rust applications with structured, contextual observability (`tracing` spans, structured fields, `EnvFilter`, and panic hooks) while banning unstructured `println!`/`eprintln!` from library and service code.

## 2. When to Use

- Initializing diagnostics/logging in a server composition root.
- Adding request/use-case spans and structured key-value events.
- Recording errors, latency, or state transitions without leaking secrets.

## 3. Core Concepts

### General Architecture Principles
- **Structured Events Over Flat Strings:** Emit key-value fields (`request_id = %id, status = 422`) rather than unstructured prose so logs are machine-queryable.
- **Spans Capture Causal Context:** A span represents a unit of work with duration (an HTTP request, a job, a transaction); events inside it inherit its context automatically.
- **Appropriate Log Levels:** `error!` (actionable failure), `warn!` (recoverable anomaly), `info!` (lifecycle/state transitions), `debug!` / `trace!` (diagnostic detail).

### Rust-Specific Implementation Rules
- **No `println!` / `eprintln!` in Libraries or Services:** Use `tracing::{info, warn, error, debug}` (or a narrow `Telemetry` trait in `app`), reserving `println!` strictly for CLI user output (`apps/tools`) or test helpers.
- **Initialize Subscriber Once at Composition Root:** Configure `tracing_subscriber` + `EnvFilter` (`RUST_LOG`) and a panic hook in `apps/server` startup—never inside `domain` or `app`.
- **Keep `domain` Free of Logging Dependencies:** Pure domain functions return `Result` / values; outer layers log outcomes.

## 4. Engineering Principles

- **Never Log Secrets or PII:** Redact tokens, passwords, and sensitive payloads before emitting fields.
- **Log Errors Once at the Boundary:** Don't log the same error at every `?` propagation step; log with full context where the error is handled (e.g., `ApiError` or job runner).
- **Use `%` (Display) and `?` (Debug) Field Sigils:** Prefer `tracing::info!(user_id = %id)` over string interpolation inside the log message.

## 5. Implementation Guidelines

1. Initialize logging/panic diagnostics once in `main.rs` (`diagnostics::init()`).
2. Instrument top-level handlers/jobs with spans carrying correlation IDs (`request_id`, `job_id`).
3. Log structured `warn!`/`error!` at boundary handlers when returning `5xx` or unexpected failures.
4. Keep `domain` pure (zero `tracing` calls inside invariant checks).

## 6. Code Examples

### Correct Implementation

```rust
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

/// Pure-`std` structured log record modeling the pattern used by `tracing` events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredEvent {
    pub level: LogLevel,
    pub target: &'static str,
    pub message: &'static str,
    pub fields: Vec<(&'static str, String)>,
}

pub trait EventSink {
    fn emit(&self, event: StructuredEvent);
}

pub fn record_request_outcome(
    sink: &dyn EventSink,
    request_id: &str,
    status: u16,
) {
    let level = if status >= 500 {
        LogLevel::Error
    } else if status >= 400 {
        LogLevel::Warn
    } else {
        LogLevel::Info
    };
    sink.emit(StructuredEvent {
        level,
        target: "api::request",
        message: "request completed",
        fields: vec![
            ("request_id", request_id.to_string()),
            ("status", status.to_string()),
        ],
    });
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
        };
        f.write_str(s)
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern: `println!` inside library/service code, unstructured string interpolation,
// and logging raw secrets.
pub fn log_bad(token: &str, status: u16) {
    println!("DEBUG: token={token} finished with {status}");
}
```

### Why Different

`record_request_outcome` emits structured key-value fields (`request_id`, `status`), selects severity systematically (`5xx` -> `Error`, `4xx` -> `Warn`), avoids `println!`, and never logs sensitive tokens.

### Practical Example

```rust
use std::cell::RefCell;

#[derive(Default)]
pub struct MemoryEventSink {
    pub events: RefCell<Vec<String>>,
}

impl MemoryEventSink {
    pub fn push_field(&self, key: &str, val: &str) {
        self.events.borrow_mut().push(format!("{key}={val}"));
    }
}
```

## 7. Anti-patterns

- **`println!` / `dbg!` Left in Production Code:** Bypasses log levels, structured formatting, and `RUST_LOG` filtering.
- **Logging Inside Every Helper (`log-and-rethrow`):** Produces 5 duplicate error lines for a single failure.
- **Unredacted Request/Header Dumps:** Leaks `Authorization` or session cookies into log aggregators.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Pure domain validation | Return `Result` (no logging) | Keeps domain pure and deterministic. |
| Expected client/validation `4xx` | `warn!` or `debug!` at API boundary | Distinguishes client errors from `5xx` outages. |
| Unexpected `5xx` / DB failure | `error!` with correlation ID | Actionable alert without leaking internals to client. |
| CLI human-readable output (`apps/tools`) | `println!` intentionally | CLI stdout is user output, not telemetry. |

## 9. Verification

```powershell
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## 10. References

- [tracing Crate Documentation](https://docs.rs/tracing/latest/tracing/)
- [tracing-subscriber EnvFilter](https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html)

## 11. Related Skills

- `rust-clean-architecture` — Keeping observability wiring in outer layers/composition root.
- `rust-security` — Never logging secrets or tokens.
- `rust-api-design` — Logging `5xx` details server-side while returning safe `ApiError` JSON.
