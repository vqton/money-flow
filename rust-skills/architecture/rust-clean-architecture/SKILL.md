---
name: rust-clean-architecture
description: >
  Structure Rust applications using Clean Architecture: strict inward
  dependency rule, pure domain/app layers, I/O adapters, and composition root.
---

# Rust Clean Architecture

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Architecture`

## 1. Objective

Enable AI agents to enforce Clean Architecture boundaries in Rust workspaces—keeping domain and application layers pure and testable while isolating HTTP, database, and clock/RNG I/O in outer adapter crates wired at a single composition root.

## 2. When to Use

- Designing a multi-crate Cargo workspace (`domain`, `app`, `store`, `api`, `server`).
- Reviewing dependencies to ensure business logic does not import web or database crates.
- Separating pure use-case orchestration from transport DTOs and persistence models.

## 3. Core Concepts

### General Architecture Principles
- **The Dependency Rule:** Source-code dependencies point strictly **inward** (`Adapters -> Application -> Domain`). Inner circles know nothing about outer circles (frameworks, SQL, HTTP).
- **Ports & Adapters (Hexagonal):** The application layer defines abstract interfaces (**ports**); outer infrastructure crates implement them (**adapters**).
- **Composition Root:** A single startup module (`main.rs` / `state.rs`) knows all concrete adapter types and wires them together.

### Rust-Specific Implementation Rules
- **Workspace Crate Enforces Boundaries:** Cargo forbids cyclic dependencies, so splitting `domain`, `app`, `store-*`, and `api` into workspace crates makes violating the Dependency Rule a **compile error**.
- **Pure `domain` `Cargo.toml`:** `domain` depends only on pure value/error crates (`thiserror`, optional `serde`)—never `tokio`, `axum`, `rusqlite`, `sqlx`, or `std::time::SystemTime::now()` inside domain rules.
- **Explicit Clock/ID Ports:** Pass timestamps and generated IDs into domain functions as parameters or via `app` port traits rather than reading system state inside `domain`.

## 4. Engineering Principles

- **Compile-Time Boundary Enforcement:** Prefer crate boundaries over honor-system folder conventions when isolation matters.
- **Keep `domain` Synchronous & Pure:** Business invariants must run in milliseconds with zero async runtime or database setup.
- **Single Responsibility per Layer:** `domain` validates invariants; `app` orchestrates use-cases; adapters translate I/O; `server` wires everything.

## 5. Implementation Guidelines

1. Place entities, value objects, and pure invariant functions in `domain` with zero I/O imports.
2. Define port traits (`Clock`, `IdGenerator`, `OrderStore`) and use-case functions/services in `app` (depending only on `domain`).
3. Implement `app` traits in concrete adapter crates (`store-sqlite`, `api`), mapping external errors into `app`/`domain` errors.
4. Wire concrete adapters into `app` services inside `apps/server` only.

## 6. Code Examples

### Correct Implementation

```rust
pub mod domain {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Ticket {
        pub id: u64,
        pub created_at_epoch_s: i64,
        pub title: String,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub enum TicketError {
        EmptyTitle,
    }

    pub fn create_ticket(id: u64, now_epoch_s: i64, title: &str) -> Result<Ticket, TicketError> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(TicketError::EmptyTitle);
        }
        Ok(Ticket {
            id,
            created_at_epoch_s: now_epoch_s,
            title: trimmed.to_string(),
        })
    }
}

pub mod app {
    use super::domain::{Ticket, TicketError, create_ticket};

    pub trait Clock {
        fn now_epoch_s(&self) -> i64;
    }

    pub trait TicketSink {
        fn save(&self, ticket: &Ticket);
    }

    pub fn open_ticket(
        clock: &dyn Clock,
        sink: &dyn TicketSink,
        id: u64,
        title: &str,
    ) -> Result<Ticket, TicketError> {
        let ticket = create_ticket(id, clock.now_epoch_s(), title)?;
        sink.save(&ticket);
        Ok(ticket)
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern: domain logic directly calls system clock and mixes persistence/UI concerns.
pub fn create_ticket_bad(title: &str) -> String {
    let now = std::time::SystemTime::now();
    println!("INSERT INTO tickets VALUES ('{title}', '{now:?}')");
    title.to_string()
}
```

### Why Different

The correct implementation keeps `domain` completely deterministic and I/O-free (`now_epoch_s` passed in), defines `Clock` and `TicketSink` ports in `app`, and lets tests inject a fake clock without touching system time or databases.

### Practical Example

```rust
use std::cell::RefCell;

pub struct FixedClock(pub i64);

pub struct MemorySink {
    pub saved: RefCell<Vec<String>>,
}

impl MemorySink {
    pub fn record(&self, item: &str) {
        self.saved.borrow_mut().push(item.to_string());
    }
}
```

## 7. Anti-patterns

- **Domain Importing Framework/DB Crates:** Putting `axum::Json` or `rusqlite::Row` inside `domain` couples core rules to transport and storage.
- **Direct `SystemTime::now()` / `Uuid::new_v4()` in Domain:** Makes domain tests non-deterministic.
- **Bypassing `app` from `api`:** Calling `store` SQL directly from HTTP handlers duplicates business rules.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Core business rule or invariant | `domain` crate (pure sync) | Fast unit tests, zero I/O deps. |
| Use-case orchestration & port traits | `app` crate | Decouples workflow from HTTP/DB. |
| Concrete DB / HTTP / CLI wiring | Outer crates + `main.rs` | Swappable adapters at composition root. |

## 9. Verification

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## 10. References

- [Clean Architecture (Robert C. Martin) — The Dependency Rule](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html)
- [The Cargo Book — Workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)

## 11. Related Skills

- `rust-modules-crates` — Workspace and visibility mechanics.
- `rust-domain-driven-design` — Modeling pure entities and value objects inside `domain`.
- `rust-dependency-injection` — Wiring ports and adapters at the composition root.
