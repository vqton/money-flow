---
name: rust-unsafe
description: >
  Minimize and isolate unsafe Rust, enforce soundness invariants, document
  // SAFETY: comments, and wrap raw pointers/FFI in safe abstractions.
---

# Rust Unsafe & Soundness

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Engineering`

## 1. Objective

Enable AI agents to avoid `unsafe` unless strictly required (FFI, hardware/OS primitives, or proven low-level internals), isolate any unavoidable `unsafe` behind tiny safe abstractions, and document every soundness invariant.

## 2. When to Use

- Interfacing with C libraries via FFI (`extern "C"`).
- Auditing or reviewing an existing `unsafe` block or `unsafe fn`.
- Deciding whether a safe `std` alternative exists before reaching for `unsafe`.

## 3. Core Concepts

- **What `unsafe` Unlocks (5 Superpowers):**
  1. Dereferencing raw pointers (`*const T`, `*mut T`).
  2. Calling `unsafe fn` (including FFI functions).
  3. Accessing or modifying `static mut` variables.
  4. Implementing an `unsafe trait` (`Send`, `Sync`).
  5. Accessing fields of a `union`.
- **`unsafe` Does NOT Turn Off the Borrow Checker:** References inside `unsafe` blocks are still borrow-checked; aliasing `&mut T` / `&T` rules still cause immediate Undefined Behavior (UB) if violated via raw pointers.
- **Safe Abstraction Boundary:** A safe function containing an `unsafe` block must uphold its invariants for **all possible safe inputs** (`#![deny(unsafe_op_in_unsafe_fn)]` in Edition 2024 requires explicit `unsafe {}` blocks even inside `unsafe fn`).
- **Edition 2024 `unsafe_op_in_unsafe_fn`:** In Edition 2024, calling unsafe operations inside an `unsafe fn` requires an explicit inner `unsafe { ... }` block with its own `// SAFETY:` comment.

## 4. Engineering Principles

- **Zero `unsafe` by Default:** Never write `unsafe` in application/domain code when safe `std` APIs (`split_at_mut`, `get`, `Cell`, `Atomic*`) exist.
- **Mandatory `// SAFETY:` Comments:** Every `unsafe { ... }` block must have a `// SAFETY:` comment explaining *why* every precondition holds.
- **Mandatory `# Safety` Doc Sections:** Every `pub unsafe fn` must document its caller preconditions under `# Safety`.
- **Tiny Isolated Surface:** Wrap FFI or raw-pointer logic in the smallest possible private module with a safe, verified public wrapper.

## 5. Implementation Guidelines

1. Check if `std` already provides a safe method (`slice::split_at_mut`, `slice::chunks_exact`, `NonNull`, `MaybeUninit` alternatives).
2. Keep `unsafe` blocks as small as possible (single operation, not an entire 50-line function).
3. Write `// SAFETY: ...` directly above every `unsafe { ... }` block.
4. Prefer `std::ptr::addr_of!` / `&raw const` / `&raw mut` (Edition 2024) over creating intermediate references to unaligned or uninitialized memory.

## 6. Code Examples

### Correct Implementation

```rust
/// Safe wrapper demonstrating minimal, well-documented `unsafe` usage only when needed,
/// contrasted with safe `std` primitives.
///
/// Splits a mutable slice into two disjoint mutable halves at `mid` using safe `std`.
pub fn split_safe<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    if mid <= slice.len() {
        Some(slice.split_at_mut(mid))
    } else {
        None
    }
}

/// Reads an aligned, non-null pointer safely after verifying invariants.
///
/// # Safety
///
/// - `ptr` must be non-null, properly aligned for `u32`, and point to an initialized `u32`.
/// - The pointee must not be mutated concurrently for the duration of this call.
pub unsafe fn read_u32_checked(ptr: *const u32) -> Option<u32> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: Caller guarantees `ptr` is aligned and points to an initialized `u32`,
    // and we just verified `ptr` is non-null.
    let val = unsafe { ptr.read() };
    Some(val)
}
```

### Incorrect Implementation

```rust
// Anti-pattern: using `unsafe` to bypass borrow checker (`static mut`) or
// missing `// SAFETY:` comments and `# Safety` docs.
static mut GLOBAL_FLAG: bool = false;

pub fn set_flag_bad(v: bool) {
    unsafe {
        GLOBAL_FLAG = v; // Data race UB if called from multiple threads!
    }
}
```

### Why Different

`split_safe` avoids `unsafe` completely by delegating to `slice::split_at_mut`, `read_u32_checked` documents `# Safety` preconditions and wraps only the single `ptr.read()` inside an explicit `unsafe {}` block (Edition 2024 compliant), whereas `GLOBAL_FLAG` introduces data-race UB where `AtomicBool` is safe and fast.

### Practical Example

```rust
use std::sync::atomic::{AtomicBool, Ordering};

/// Safe replacement for `static mut`: zero `unsafe`, thread-safe by construction.
static FEATURE_ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_feature_enabled(enabled: bool) {
    FEATURE_ENABLED.store(enabled, Ordering::Release);
}

pub fn is_feature_enabled() -> bool {
    FEATURE_ENABLED.load(Ordering::Acquire)
}
```

## 7. Anti-patterns

- **`unsafe` to Silence the Borrow Checker:** Transmuting lifetimes (`mem::transmute`) or casting `&T` to `&mut T` is instant UB.
- **`static mut` Globals:** Almost always UB under concurrency; use `Atomic*`, `OnceLock`, or `Mutex`.
- **Large `unsafe { ... }` Functions:** Hides which exact line relies on which invariant.
- **Missing `# Safety` / `// SAFETY:`:** Fails `clippy::missing_safety_doc` and `clippy::undocumented_unsafe_blocks`.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Safe `std` API exists (`split_at_mut`, `Atomic*`) | Use safe `std` | Zero UB risk. |
| C FFI call or low-level pointer operation required | Tiny private `unsafe` + safe wrapper | Contains soundness surface. |
| Writing `unsafe fn` in Edition 2024 | Add `# Safety` docs + inner `unsafe {}` | Required by Edition 2024 & Clippy. |
| Global mutable state needed | `OnceLock` / `Atomic*` / `Mutex` | Thread-safe without `static mut`. |

## 9. Verification

```powershell
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Programming Language — Ch. 20.1: Unsafe Rust](https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/)
- [Rust Edition Guide 2024 — `unsafe_op_in_unsafe_fn`](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html)
- [Clippy Lint — undocumented_unsafe_blocks](https://rust-lang.github.io/rust-clippy/master/index.html#undocumented_unsafe_blocks)

## 11. Related Skills

- `rust-ownership-borrowing` — Aliasing rules that `unsafe` must never violate.
- `rust-documentation` — Writing `# Safety` contract sections.
- `rust-security` — Preventing memory-safety and concurrency vulnerabilities.
