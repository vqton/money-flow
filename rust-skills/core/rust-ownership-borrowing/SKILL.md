---
name: rust-ownership-borrowing
description: >
  Use when designing function parameters, resolving borrow-checker errors, deciding
  between borrowing, moving, or cloning, or using Rc/Arc/RefCell.
---

# Rust Ownership & Borrowing

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective
Manage memory safely without garbage collection by applying move semantics and borrowing rules before reaching for `.clone()`.

## 2. When to Use
- Designing struct fields and function signatures (`T`, `&T`, `&mut T`, `&str`, `&[T]`).
- Fixing `use of moved value` or `cannot borrow as mutable more than once` compiler errors.

## 3. Core Concepts
- **Single Owner:** Every value has one owner; assignment or pass-by-value moves non-`Copy` types.
- **Borrowing Invariant:** Either **any number of shared references (`&T`)** OR **one exclusive mutable reference (`&mut T`)** at a time.
- **Drop / RAII:** Resources release deterministically when the owner goes out of scope.
- **Shared Ownership / Interior Mutability:** `Rc<T>` (single-thread), `Arc<T>` (multi-thread), `Cell<T>`/`RefCell<T>` (runtime borrow check).

## 4. Engineering Principles
- Borrow (`&T`, `&str`, `&[T]`) in function inputs unless the function needs ownership.
- Never `.clone()` to silence a borrow error without checking if borrowing or splitting fields solves it.
- Keep `&mut` borrows scoped as short as possible.

## 5. Implementation Guidelines
1. Take `&str` instead of `&String` and `&[T]` instead of `&Vec<T>` in parameters.
2. Return owned values (`String`, `Vec<T>`, structs) from constructors and builders.
3. Split structs into disjoint fields or helper functions when borrowing two fields simultaneously (`&mut self.a`, `&self.b`).
4. Reserve `Arc<Mutex<T>>` / `RefCell<T>` for genuinely shared state; avoid `RefCell` in multi-threaded code.

## 6. Code Examples

### Correct Implementation
```rust
pub fn total_len(items: &[String]) -> usize {
    items.iter().map(String::len).sum()
}
```

### Incorrect Implementation
```rust
// Forces caller to move or clone a Vec, and takes &String unnecessarily.
pub fn total_len_bad(items: Vec<String>) -> usize {
    items.iter().map(|s| s.len()).sum()
}
```

### Why Different
Borrowing `&[String]` accepts `&Vec<String>`, arrays, and sub-slices with zero allocation or ownership transfer.

### Practical Example
```rust
pub struct LedgerBuffer {
    entries: Vec<i64>,
    sealed: bool,
}

impl LedgerBuffer {
    pub fn push_if_open(&mut self, val: i64) -> bool {
        if self.sealed {
            return false;
        }
        self.entries.push(val);
        true
    }

    pub fn sum(&self) -> i64 {
        self.entries.iter().sum()
    }
}
```

## 7. Anti-patterns
- **Reflexive `.clone()`:** Hides design flaws and wastes heap allocations.
- **Accepting `&Vec<T>` or `&String`:** Over-constrains callers; triggers `clippy::ptr_arg`.
- **Holding `RefCell::borrow_mut()` across calls:** Panics at runtime on re-entrant borrow.

## 8. Decision Rules

| Need | Choice | Rationale |
|---|---|---|
| Read-only access to caller data | `&T` / `&str` / `&[T]` | Zero-cost borrow |
| Mutate caller data in place | `&mut T` | Exclusive access |
| Store or consume value | `T` (owned) | Caller transfers ownership |
| Share read-only across threads | `Arc<T>` | Atomic refcount |

## 9. Verification
- `cargo check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`

## 10. References
- https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
- https://doc.rust-lang.org/stable/rust-by-example/scope.html
- https://doc.rust-lang.org/std/sync/struct.Arc.html

## 11. Related Skills
- `rust-lifetimes`
- `rust-collections-iterators`
- `rust-performance`
