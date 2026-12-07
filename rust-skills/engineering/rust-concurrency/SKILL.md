---
name: rust-concurrency
description: >
  Write race-free concurrent Rust using Send/Sync, std::thread, mpsc channels,
  Arc<Mutex<T>>/RwLock, scoped threads, and async/blocking boundaries.
---

# Rust Concurrency

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Engineering`

## 1. Objective

Enable AI agents to build thread-safe, deadlock-free concurrent Rust code using `Send`/`Sync`, message passing (`mpsc`), shared state (`Arc<Mutex<T>>`), and clear async-vs-blocking boundaries.

## 2. When to Use

- Sharing state across threads (`Arc<Mutex<T>>`, `Arc<RwLock<T>>`, atomics).
- Designing worker actors or pipelines with `std::sync::mpsc` channels.
- Running parallel scoped borrows with `std::thread::scope`.
- Preventing blocking calls (e.g., synchronous SQLite/file I/O) from starving an async executor.

## 3. Core Concepts

- **`Send` & `Sync`:**
  - `Send`: Safe to transfer ownership across thread boundaries (`Rc<T>` is `!Send`; `Arc<T>` is `Send` when `T: Send + Sync`).
  - `Sync`: Safe to share immutable references `&T` across threads (`T: Sync` iff `&T: Send`; `Cell`/`RefCell` are `!Sync`, `Mutex<T>` is `Sync`).
- **Message Passing (`mpsc`):** Prefer owning state inside a single actor/worker thread and sending commands over a channel rather than scattering locks across call sites.
- **Scoped Threads (`std::thread::scope`):** Borrow stack data across spawned threads safely because the scope joins all threads before returning.
- **Async vs. Blocking:** Never hold a `std::sync::Mutex` guard across an `.await` point or run blocking CPU/disk work directly on an async runtime worker thread (offload via `spawn_blocking` or a dedicated actor).

## 4. Engineering Principles

- **Message Passing Over Shared Locks:** Default to channels/single-owner actors when coordinating stateful resources (like a database writer).
- **Minimal Lock Scope:** Acquire `Mutex`/`RwLock`, read/mutate the minimum data, and drop the guard immediately before I/O or `.await`.
- **Consistent Lock Ordering:** If two locks must be held together, always acquire them in the same global order to prevent deadlocks.
- **Handle Poisoning Explicitly:** Never blindly `.unwrap()` a `Mutex::lock()` without deciding whether poisoning should propagate or abort.

## 5. Implementation Guidelines

1. Use `std::thread::scope` when threads only need borrowed stack slices for the duration of a function.
2. Use `std::sync::mpsc::channel` (or bounded `sync_channel`) for actor command loops.
3. Wrap shared immutable config in `Arc<Config>` (no `Mutex` needed).
4. Use `std::sync::atomic` (`AtomicBool`, `AtomicU64`) for simple flags/counters instead of `Mutex<bool>`.

## 6. Code Examples

### Correct Implementation

```rust
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

/// Single-writer actor pattern: owns mutable state without exposing locks to callers.
pub fn run_counter_actor(commands: Vec<i64>) -> i64 {
    let (tx, rx) = mpsc::channel::<i64>();
    let handle = thread::spawn(move || {
        let mut total: i64 = 0;
        while let Ok(delta) = rx.recv() {
            total = total.saturating_add(delta);
        }
        total
    });

    for cmd in commands {
        let _ = tx.send(cmd);
    }
    drop(tx); // Closes channel so the actor loop exits cleanly.
    handle.join().unwrap_or(0)
}

/// Scoped threads borrowing stack data without `Arc`.
pub fn parallel_sum(chunks: &[&[i64]]) -> i64 {
    let total = Arc::new(Mutex::new(0i64));
    thread::scope(|s| {
        for chunk in chunks {
            let total_ref = Arc::clone(&total);
            s.spawn(move || {
                let local: i64 = chunk.iter().sum();
                if let Ok(mut guard) = total_ref.lock() {
                    *guard = guard.saturating_add(local);
                }
            });
        }
    });
    total.lock().map(|g| *g).unwrap_or(0)
}
```

### Incorrect Implementation

```rust
use std::sync::{Arc, Mutex};

// Anti-pattern: holding a MutexGuard across an expensive/blocking operation or nested lock.
pub fn bad_transfer(a: &Arc<Mutex<i64>>, b: &Arc<Mutex<i64>>, amount: i64) {
    let mut ga = a.lock().unwrap();
    let mut gb = b.lock().unwrap(); // Deadlocks if another thread locks (b, a)!
    *ga -= amount;
    *gb += amount;
}
```

### Why Different

The actor pattern eliminates lock contention completely, scoped threads avoid unnecessary `'static` cloning, and computing `local` outside the `Mutex` keeps the critical section tiny.

### Practical Example

```rust
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub fn run_until_stopped(iterations: usize) -> usize {
    let stop = Arc::new(AtomicBool::new(false));
    let worker_stop = Arc::clone(&stop);

    let handle = thread::spawn(move || {
        let mut count = 0;
        while !worker_stop.load(Ordering::Acquire) && count < iterations {
            count += 1;
        }
        count
    });

    let completed = handle.join().unwrap_or(0);
    stop.store(true, Ordering::Release);
    completed
}
```

## 7. Anti-patterns

- **Holding `std::sync::MutexGuard` Across `.await`:** Can deadlock async executor worker threads; drop the guard first or use a channel/async-aware lock.
- **Inconsistent Lock Acquisition Order:** Locking `(A, B)` in one function and `(B, A)` in another invites deadlocks.
- **Unbounded `Mutex` Critical Sections:** Performing network, disk, or heavy computation while holding a lock.
- **Using `Mutex<usize>` for a Counter:** `AtomicUsize` is lock-free and faster.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Thread needs borrowed stack data temporarily | `std::thread::scope` | No `'static` or `Arc` overhead. |
| Single owner serializing writes (e.g., DB writer) | `mpsc` channel + actor thread | Zero lock contention, clear ownership. |
| Simple shared flag or counter | `AtomicBool` / `AtomicU64` | Lock-free, cannot poison or deadlock. |
| Read-heavy shared map across threads | `Arc<RwLock<T>>` (short guards) | Concurrent readers without blocking each other. |

## 9. Verification

```powershell
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Programming Language — Ch. 16: Fearless Concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [std::sync — Rust Standard Library](https://doc.rust-lang.org/std/sync/index.html)
- [std::thread::scope — Rust Standard Library](https://doc.rust-lang.org/std/thread/fn.scope.html)
- [Rustonomicon — Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)

## 11. Related Skills

- `rust-ownership-borrowing` — Why `Send`/`Sync` prevent data races at compile time.
- `rust-lifetimes` — `'static` bounds on `thread::spawn` vs. scoped borrows.
- `rust-sqlite-transactions` — Single-writer actor pattern for SQLite.
