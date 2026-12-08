---
name: rust-dependency-injection
description: >
  Wire dependencies in Rust cleanly using constructor injection, generic static
  dispatch (<S: Port>), and trait objects (Arc<dyn Port>) without DI containers.
---

# Rust Dependency Injection

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Architecture`

## 1. Objective

Enable AI agents to inject dependencies explicitly in Rust using constructor injection, choosing cleanly between zero-cost generics (`<T: Port>`) and trait objects (`Arc<dyn Port>` / `&dyn Port`) without runtime reflection or global singletons.

## 2. When to Use

- Passing repositories, clocks, mailers, or loggers into application services.
- Building `AppState` in `main.rs` / composition root.
- Swapping real adapters for in-memory fakes in unit and integration tests.

## 3. Core Concepts

### General Architecture Principles
- **Dependency Inversion:** High-level use-cases depend on abstract interfaces (ports), never on concrete infrastructure classes.
- **Constructor Injection:** Dependencies are passed explicitly when constructing a service or calling a use-case, making the dependency graph transparent and testable.
- **No Global Service Locators:** Avoid hidden global singletons that obscure dependencies and break parallel tests.

### Rust-Specific Implementation Rules
- **No Reflection DI Frameworks Needed:** Rust has no runtime reflection; explicit struct fields and function parameters are idiomatic, fast, and compile-time checked.
- **Static (`<P: Port>`) vs. Dynamic (`Arc<dyn Port>`):**
  - Use generics `Service<R, C>` when a service has 1–3 dependencies and performance/zero-allocation matters.
  - Use `Arc<dyn Port>` (with `Send + Sync`) inside shared web `AppState` when avoiding generic type proliferation across dozens of HTTP handlers.

## 4. Engineering Principles

- **Explicit Over Magic:** Prefer plain structs (`struct Service<R> { repo: R }`) over macros or global registries.
- **Testability by Construction:** Any service must accept an in-memory fake in `#[cfg(test)]` with zero mocking frameworks.
- **Keep Trait Surfaces Small (ISP):** Inject narrow single-purpose traits (`Clock`, `AuditLog`) instead of one giant `AppContext` trait.

## 5. Implementation Guidelines

1. Define focused port traits (`Send + Sync` if shared across async/threaded handlers).
2. Accept dependencies via `pub fn new(...)` on application services or directly as parameters on stateless use-case functions.
3. Instantiate concrete adapters once in the composition root (`main.rs`) and pass them into `AppState`.
4. Use generic `<R: Repo>` in core libraries and `Arc<dyn Repo>` at HTTP/server boundaries if type signatures grow noisy.

## 6. Code Examples

### Correct Implementation

```rust
use std::sync::Arc;

pub trait Notifier: Send + Sync {
    fn notify(&self, target: &str, message: &str);
}

/// Static-dispatch constructor injection (zero vtable overhead).
pub struct AlertService<N> {
    notifier: N,
}

impl<N: Notifier> AlertService<N> {
    pub fn new(notifier: N) -> Self {
        Self { notifier }
    }

    pub fn send_alert(&self, target: &str) {
        self.notifier.notify(target, "threshold exceeded");
    }
}

/// Dynamic-dispatch state container for multi-handler server wiring.
#[derive(Clone)]
pub struct AppServices {
    pub notifier: Arc<dyn Notifier>,
}

impl AppServices {
    pub fn new(notifier: Arc<dyn Notifier>) -> Self {
        Self { notifier }
    }
}
```

### Incorrect Implementation

```rust
use std::sync::OnceLock;

// Anti-pattern: global mutable/static service locator couples all callers and breaks test isolation.
static GLOBAL_MODE: OnceLock<String> = OnceLock::new();

pub fn get_mode_bad() -> &'static str {
    GLOBAL_MODE.get().map(String::as_str).unwrap_or("prod")
}
```

### Why Different

Constructor injection (`AlertService::new` and `AppServices::new`) makes dependencies explicit in the type signature, allows each unit test to pass its own isolated fake without global state, and lets callers pick static or dynamic dispatch deliberately.

### Practical Example

```rust
use std::sync::Mutex;

pub trait AuditSink {
    fn record(&self, event: &str);
}

#[derive(Default)]
pub struct FakeAuditSink {
    events: Mutex<Vec<String>>,
}

impl FakeAuditSink {
    pub fn events(&self) -> Vec<String> {
        self.events.lock().map(|g| g.clone()).unwrap_or_default()
    }
}

impl AuditSink for FakeAuditSink {
    fn record(&self, event: &str) {
        if let Ok(mut guard) = self.events.lock() {
            guard.push(event.to_string());
        }
    }
}

pub fn execute_action(audit: &dyn AuditSink, name: &str) {
    audit.record(name);
}
```

## 7. Anti-patterns

- **Global Singletons (`OnceLock` / `static`) for Swappable Services:** Breaks parallel tests and hides dependencies.
- **Fat `GodContext` Trait:** Passing a 20-method trait into a function that only needs `now_epoch_s()`.
- **Mocking Frameworks Where a 10-Line Fake Struct Works:** Hand-written `Fake*` structs are faster, clearer, and require zero macro magic.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Core library / 1–3 dependencies | Generic `Service<A, B>` | Zero vtable overhead, clean monomorphization. |
| HTTP server `AppState` shared across many routes | `Arc<dyn Port>` | Avoids generic explosion in router signatures. |
| Unit testing a service | In-memory `FakePort` struct | Deterministic, fast, zero external deps. |

## 9. Verification

```powershell
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Programming Language — Ch. 17/18: Trait Objects & Generics](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [Martin Fowler — Inversion of Control Containers and the Dependency Injection Pattern](https://martinfowler.com/articles/injection.html)

## 11. Related Skills

- `rust-traits-generics` — Static vs. dynamic dispatch mechanics.
- `rust-clean-architecture` — Composition root and dependency direction.
- `rust-repository-pattern` — Injecting persistence ports.
