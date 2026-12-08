---
name: rust-sqlite-transactions
description: >
  Implement safe SQLite persistence in Rust with WAL mode, synchronous=FULL,
  foreign_keys=ON, BEGIN IMMEDIATE, single-writer actors, and parameterized SQL.
---

# Rust SQLite & Transaction Management

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Architecture`

## 1. Objective

Enable AI agents to build corruption-resistant, deadlock-free SQLite persistence layers in Rust using single-writer serialization, `BEGIN IMMEDIATE`, strict PRAGMA safety settings, and parameterized queries.

## 2. When to Use

- Configuring SQLite connections (`WAL`, `synchronous=FULL`, `foreign_keys=ON`, `busy_timeout`).
- Designing single-writer actors or connection pools for `rusqlite`.
- Executing multi-statement atomic mutations (`BEGIN IMMEDIATE .. COMMIT`).
- Running versioned schema migrations or online backups (`VACUUM INTO` / Backup API).

## 3. Core Concepts

### General Architecture Principles
- **ACID Unit of Work:** Every multi-row mutation (plus any required audit log insert) runs in a single atomic transaction; either all writes commit or all roll back.
- **Single-Writer Serialization:** SQLite allows concurrent readers alongside **one** writer in WAL mode; serializing writes through one writer prevents `SQLITE_BUSY` write-lock contention.
- **No Network Shares:** Never place SQLite database files on SMB/NFS network mounts (broken file locking risks database corruption).

### Rust-Specific Implementation Rules
- **Mandatory Connection PRAGMAs:** On every opened connection, set:
  - `PRAGMA journal_mode = WAL;`
  - `PRAGMA synchronous = FULL;`
  - `PRAGMA foreign_keys = ON;`
  - `PRAGMA busy_timeout = 5000;`
- **`BEGIN IMMEDIATE` for Write Transactions:** Acquires the write lock upfront rather than upgrading mid-transaction (preventing `SQLITE_BUSY` deadlocks that ignore `busy_timeout`).
- **Single-Writer Actor (`mpsc` Channel):** Own the write `Connection` inside one dedicated thread receiving write commands over a channel (`std::sync::mpsc` or bounded channel), while read-only connections serve queries concurrently.
- **Parameterized SQL Only:** Always pass `params![...]` (never `format!`) for values.

## 4. Engineering Principles

- **Zero String-Interpolated SQL:** Every SQL literal must be static or validated against a strict allowlist; user values always bind as parameters.
- **Explicit Rollback on Error:** Drop/rollback uncommitted transactions cleanly via RAII (`Transaction` drop semantics).
- **Embedded Checksummed Migrations:** Apply schema migrations deterministically inside a transaction at startup.

## 5. Implementation Guidelines

1. Apply `WAL`, `synchronous=FULL`, `foreign_keys=ON`, and `busy_timeout` immediately when opening any SQLite connection.
2. Wrap write operations in `BEGIN IMMEDIATE` (`TransactionBehavior::Immediate` in `rusqlite`).
3. Route all writes for a database file through a single writer thread/actor; keep read connections separate and read-only (`SQLITE_OPEN_READ_ONLY`).
4. Use SQLite's Online Backup API or `VACUUM INTO` for live backups—never `cp`/`fs::copy` on an open WAL database.

## 6. Code Examples

### Correct Implementation

```rust
use std::sync::mpsc;
use std::thread;

/// Command envelope sent to a single-writer SQLite actor.
pub enum WriteCommand {
    AppendLog {
        entry: String,
        reply: mpsc::Sender<Result<(), String>>,
    },
}

/// Pure-`std` single-writer actor skeleton demonstrating serialized writes
/// (in `store-sqlite`, the worker thread owns `rusqlite::Connection` with `BEGIN IMMEDIATE`).
pub struct SingleWriterHandle {
    tx: mpsc::Sender<WriteCommand>,
}

impl SingleWriterHandle {
    pub fn spawn_in_memory() -> (Self, thread::JoinHandle<()>) {
        let (tx, rx) = mpsc::channel::<WriteCommand>();
        let handle = thread::spawn(move || {
            let mut committed_log: Vec<String> = Vec::new();
            while let Ok(cmd) = rx.recv() {
                match cmd {
                    WriteCommand::AppendLog { entry, reply } => {
                        // Represents atomic `BEGIN IMMEDIATE` -> execute -> `COMMIT`.
                        committed_log.push(entry);
                        let _ = reply.send(Ok(()));
                    }
                }
            }
        });
        (Self { tx }, handle)
    }

    pub fn append_sync(&self, entry: impl Into<String>) -> Result<(), String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx
            .send(WriteCommand::AppendLog {
                entry: entry.into(),
                reply: reply_tx,
            })
            .map_err(|_| "writer actor stopped".to_string())?;
        reply_rx
            .recv()
            .map_err(|_| "writer actor dropped reply".to_string())?
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern: string-formatted SQL (SQL injection) and unserialized concurrent writers
// using deferred transactions (causes SQLITE_BUSY upgrades).
pub fn build_query_bad(user_id: &str) -> String {
    format!("SELECT * FROM accounts WHERE id = '{user_id}'")
}
```

### Why Different

The single-writer actor serializes all mutations sequentially without lock contention, matching `rusqlite` `BEGIN IMMEDIATE` semantics, whereas `format!` SQL invites injection and concurrent deferred writes trigger `SQLITE_BUSY` failures.

### Practical Example

```rust
/// Canonical SQLite PRAGMA initialization list applied on every connection open.
pub const REQUIRED_SQLITE_PRAGMAS: &[&str] = &[
    "PRAGMA journal_mode = WAL;",
    "PRAGMA synchronous = FULL;",
    "PRAGMA foreign_keys = ON;",
    "PRAGMA busy_timeout = 5000;",
];

pub fn validate_pragma_set(applied: &[&str]) -> bool {
    REQUIRED_SQLITE_PRAGMAS
        .iter()
        .all(|req| applied.contains(req))
}
```

## 7. Anti-patterns

- **File-Copying an Open WAL Database:** Copies stale/uncheckpointed state and corrupts backups; use `VACUUM INTO` or SQLite Online Backup API.
- **`PRAGMA synchronous = OFF` / `NORMAL` on Financial/Audit Data:** Risks losing committed transactions on power loss.
- **Omitting `PRAGMA foreign_keys = ON`:** SQLite disables foreign-key enforcement per connection by default!
- **Running Blocking `rusqlite` Calls Directly on Async Runtime Threads:** Starves Tokio executor; use a dedicated writer actor thread.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Write transaction | `BEGIN IMMEDIATE` | Acquires write lock upfront; avoids upgrade deadlock. |
| Multiple threads writing to same DB | Single-writer `mpsc` actor | Eliminates `SQLITE_BUSY` write contention. |
| Live backup of active DB | `VACUUM INTO` / Backup API | Consistent snapshot without stopping readers. |
| Query parameters | Bound `params![...]` | Prevents SQL injection and enables plan caching. |

## 9. Verification

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## 10. References

- [SQLite Docs — Write-Ahead Logging (WAL)](https://www.sqlite.org/wal.html)
- [SQLite Docs — Transactions (`BEGIN IMMEDIATE`)](https://www.sqlite.org/lang_transaction.html)
- [SQLite Docs — PRAGMA Statements](https://www.sqlite.org/pragma.html)

## 11. Related Skills

- `rust-concurrency` — Channel-based actor pattern and blocking/async boundaries.
- `rust-repository-pattern` — Wrapping SQLite persistence behind clean traits.
- `rust-security` — Parameterized SQL and preventing injection.
