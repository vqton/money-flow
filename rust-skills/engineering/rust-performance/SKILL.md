---
name: rust-performance
description: >
  Write fast, low-allocation Rust by avoiding unnecessary clones, pre-sizing
  collections, fusing iterators, using Cow<str>, and benchmarking before tuning.
---

# Rust Performance

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Engineering`

## 1. Objective

Enable AI agents to write allocation-conscious, cache-friendly Rust by default and apply targeted optimizations backed by measurement rather than guesswork.

## 2. When to Use

- Processing large slices, strings, or collections in hot loops.
- Eliminating redundant `.clone()`, `String` allocations, or intermediate `.collect::<Vec<_>>()`.
- Choosing between `String`, `&str`, and `Cow<'_, str>` for conditional transformations.
- Deciding when to pre-allocate (`with_capacity`) or use stack arrays (`[T; N]`).

## 3. Core Concepts

- **Zero-Cost Abstractions:** Iterators, generics, and newtypes compile down to tight loops with no runtime overhead—provided you don't force heap allocations inside them.
- **Heap vs. Stack:** Stack values (`Copy`, fixed arrays `[u8; 32]`) are nearly free; `String`, `Vec`, and `Box` allocate on the heap.
- **Amortized Growth (`with_capacity`):** `Vec::with_capacity(n)` and `String::with_capacity(n)` eliminate repeated reallocations and `memcpy`s when size is known.
- **`Cow<'a, str>` (Clone-on-Write):** Returns a zero-allocation `Cow::Borrowed` when no modification is needed and allocates `Cow::Owned` only on the slow path.
- **Measure First:** Never sacrifice readability or add `unsafe` for micro-optimizations without profiling (`cargo bench`, flamegraphs) in `--release` mode.

## 4. Engineering Principles

- **Correctness Before Speed:** Never weaken invariants or introduce `unsafe` just to save a bounds check without profiling proof.
- **Avoid Allocations in Hot Loops:** Reuse buffers (`buf.clear()`), borrow `&str`/`&[T]`, and fuse iterator chains.
- **Profile `--release` Builds:** Debug builds omit inlining and bounds-check elimination; never benchmark `cargo test` or unoptimized debug binaries.
- **Keep `#[inline]` Rare:** The compiler already inlines within crates; reserve `#[inline]` for tiny cross-crate hot-path helpers.

## 5. Implementation Guidelines

1. Replace `format!("{a}{b}")` or `.to_string()` inside loops with `write!(&mut buf, ...)` or `buf.push_str(...)` on a reused `String`.
2. Pre-size `Vec::with_capacity` and `HashMap::with_capacity` when input length is known.
3. Return `Cow<'_, str>` when 90% of inputs pass through unchanged and only edge cases need escaping/normalizing.
4. Prefer `BTreeMap` or sorted `Vec` + `binary_search` for small static lookup tables over `HashMap`.

## 6. Code Examples

### Correct Implementation

```rust
use std::borrow::Cow;

/// Zero-allocation on the fast path: only allocates a `String` if whitespace trimming
/// or replacement is actually needed.
pub fn normalize_ascii_spaces(input: &str) -> Cow<'_, str> {
    if !input.contains('\t') {
        return Cow::Borrowed(input);
    }
    Cow::Owned(input.replace('\t', " "))
}

/// Reuses a single output buffer and pre-sizes capacity once.
pub fn join_csv_row(fields: &[&str]) -> String {
    let estimated: usize = fields.iter().map(|s| s.len() + 1).sum();
    let mut out = String::with_capacity(estimated);
    for (idx, field) in fields.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(field);
    }
    out
}
```

### Incorrect Implementation

```rust
// Anti-pattern: allocates a new String on every iteration and reallocates `out` repeatedly.
pub fn join_csv_bad(fields: &[&str]) -> String {
    let mut out = String::new();
    for (idx, field) in fields.iter().enumerate() {
        if idx > 0 {
            out = format!("{out},");
        }
        out = format!("{out}{}", field.to_string());
    }
    out
}
```

### Why Different

`join_csv_bad` allocates `2 * N` temporary `String`s. `join_csv_row` computes exact capacity once and appends in-place with zero extra heap allocations, while `normalize_ascii_spaces` avoids allocating entirely when no `\t` is present.

### Practical Example

```rust
/// Sums top `k` positive values using a single pass without cloning the input slice.
pub fn sum_positive_above(values: &[i64], threshold: i64) -> i64 {
    values
        .iter()
        .copied()
        .filter(|&v| v > threshold)
        .fold(0i64, i64::saturating_add)
}
```

## 7. Anti-patterns

- **`format!` Inside Loops:** Allocates a fresh `String` on every iteration; use `std::fmt::Write::write!` into a reused buffer.
- **Unnecessary `.clone()` to Fight the Borrow Checker:** Often indicates a signature should take `&T` or split borrows instead of owning `T`.
- **Benchmarking Debug Mode:** Unoptimized builds distort performance by 10–100x.
- **Premature `unsafe` / `#[inline(always)]`:** Adds soundness risk and bloats instruction cache without proven bottleneck data.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Most inputs need no modification | `Cow<'_, str>` | Zero allocation on common path. |
| Output size is known or easily estimated | `Vec::with_capacity` / `String::with_capacity` | Single heap allocation. |
| Repeated string formatting in a loop | Reuse `String` + `push_str` / `write!` | Eliminates per-iteration allocations. |
| Suspected bottleneck | Measure `--release` first | Avoids speculative complexity. |

## 9. Verification

```powershell
cargo build --release --workspace
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [std::borrow::Cow — Rust Standard Library](https://doc.rust-lang.org/std/borrow/enum.Cow.html)
- [The Rust Programming Language — Ch. 13.4: Comparing Performance](https://doc.rust-lang.org/book/ch13-04-performance.html)

## 11. Related Skills

- `rust-collections-iterators` — Fusing iterator adapters without intermediate `Vec`s.
- `rust-idiomatic-code` — Borrowing parameters (`&str`, `&[T]`) cleanly.
- `rust-ownership-borrowing` — Avoiding redundant clones via borrowing.
