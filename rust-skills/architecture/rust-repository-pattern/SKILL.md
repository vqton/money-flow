---
name: rust-repository-pattern
description: >
  Design clean Repository port traits in Rust application layers and concrete
  persistence adapters in storage crates without leaking SQL or ORM details.
---

# Rust Repository Pattern

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Architecture`

## 1. Objective

Enable AI agents to define clean, aggregate-focused repository traits in the application layer and implement them in concrete persistence crates without leaking SQL, connection handles, or storage-specific errors into domain/app logic.

## 2. When to Use

- Abstracting persistence behind traits (`UserRepository`, `OrderRepository`) for clean architecture and testability.
- Mapping database errors into application/domain error enums.
- Designing unit-of-work boundaries so multi-step mutations commit atomically.

## 3. Core Concepts

### General Architecture Principles
- **Aggregate-Oriented Persistence:** One repository per aggregate root—not one generic `CrudRepo<T>` for every table.
- **Storage-Agnostic Contract:** Repository method signatures speak purely in domain types and domain/storage errors, hiding SQL dialects, row types, and connection pools.
- **Unit of Work:** Multi-entity atomic writes belong inside a single repository/unit-of-work transaction rather than separate auto-committed calls.

### Rust-Specific Implementation Rules
- **Trait Port in `app`, Adapter in `store-*`:** Define `pub trait OrderRepo` in `app`; implement `impl OrderRepo for SqliteOrderRepo` in `store-sqlite`.
- **Avoid Leaky Return Types:** Never return `rusqlite::Row` or `sqlx::Error` from repository trait methods; map storage errors to `RepoError` (e.g., `NotFound`, `Conflict`, `Unavailable`).
- **Keep Traits Sync Unless Async Is Required:** Synchronous traits work naturally with `rusqlite` single-writer actors; avoid forcing `async_trait` boxing where sync suffices.

## 4. Engineering Principles

- **No Business Rules in Repositories:** Repositories execute queries and map rows; invariant validation stays in `domain` / `app`.
- **No SQL in Handlers or Domain:** All SQL lives strictly inside the persistence adapter crate.
- **Interface Segregation:** Split read-only query traits from write/command traits when consumers only need reads.

## 5. Implementation Guidelines

1. Define a focused `RepoError` enum (`NotFound`, `Conflict`, `Storage(String)`) in `app`.
2. Write one trait per aggregate with explicit domain parameters and return types.
3. Implement an in-memory `BTreeMap`/`Mutex` fake alongside or in `testkit` for fast `app` unit tests.
4. Keep transaction boundaries (`BEGIN IMMEDIATE .. COMMIT`) inside the concrete adapter's atomic method.

## 6. Code Examples

### Correct Implementation

```rust
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RepoError {
    DuplicateId(u64),
    NotFound(u64),
    BackendFailure(String),
}

impl fmt::Display for RepoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "duplicate account id {id}"),
            Self::NotFound(id) => write!(f, "account {id} not found"),
            Self::BackendFailure(msg) => write!(f, "storage failure: {msg}"),
        }
    }
}

impl std::error::Error for RepoError {}

/// Clean port trait in `app`: zero SQL or storage driver types.
pub trait AccountRepository {
    fn insert(&self, account: &Account) -> Result<(), RepoError>;
    fn find_by_id(&self, id: u64) -> Result<Option<Account>, RepoError>;
}

/// In-memory adapter for fast unit tests.
#[derive(Default)]
pub struct InMemoryAccountRepo {
    rows: Mutex<BTreeMap<u64, Account>>,
}

impl AccountRepository for InMemoryAccountRepo {
    fn insert(&self, account: &Account) -> Result<(), RepoError> {
        let mut guard = self
            .rows
            .lock()
            .map_err(|_| RepoError::BackendFailure("mutex poisoned".to_string()))?;
        if guard.contains_key(&account.id) {
            return Err(RepoError::DuplicateId(account.id));
        }
        guard.insert(account.id, account.clone());
        Ok(())
    }

    fn find_by_id(&self, id: u64) -> Result<Option<Account>, RepoError> {
        let guard = self
            .rows
            .lock()
            .map_err(|_| RepoError::BackendFailure("mutex poisoned".to_string()))?;
        Ok(guard.get(&id).cloned())
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern: generic catch-all trait leaking raw SQL strings and untyped rows.
pub trait BadGenericRepo {
    fn execute_raw_sql(&self, sql: &str) -> Result<Vec<Vec<String>>, String>;
}
```

### Why Different

`AccountRepository` speaks in domain `Account` structs and structured `RepoError` variants, enabling compile-time checking and zero-dependency `InMemoryAccountRepo` tests, whereas `BadGenericRepo` leaks SQL into callers.

### Practical Example

```rust
pub trait ReadOnlyLookup {
    fn exists(&self, key: &str) -> bool;
}

pub fn ensure_present(lookup: &dyn ReadOnlyLookup, key: &str) -> Result<(), &'static str> {
    if lookup.exists(key) {
        Ok(())
    } else {
        Err("required record missing")
    }
}
```

## 7. Anti-patterns

- **Leaky DB Error Types:** Putting `rusqlite::Error` directly in `app` trait signatures forces `app` to depend on `rusqlite`.
- **One Giant `Database` Trait with 40 Methods:** Violates Interface Segregation and makes testing painful.
- **Business Logic Inside SQL Adapters:** Hides domain rules inside `WHERE` clauses or repository methods instead of `domain`.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Multiple writes must succeed/fail together | Single atomic repo method | Encapsulates DB transaction cleanly. |
| Adapter error needs caller handling | Map to `RepoError` enum | Keeps `app` decoupled from DB driver. |
| Testing `app` use-cases | `InMemory*Repo` fake | Fast, isolated, no disk I/O. |

## 9. Verification

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## 10. References

- [Patterns of Enterprise Application Architecture — Repository (Martin Fowler)](https://martinfowler.com/eaaCatalog/repository.html)
- [The Rust Programming Language — Ch. 10.2: Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)

## 11. Related Skills

- `rust-clean-architecture` — Ports-and-adapters workspace layering.
- `rust-sqlite-transactions` — Implementing `store-sqlite` adapters safely.
- `rust-dependency-injection` — Injecting repository traits into services.
