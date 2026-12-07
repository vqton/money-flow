---
name: rust-collections-iterators
description: >
  Use Rust standard collections (Vec, HashMap, BTreeMap, HashSet), zero-cost
  Iterator adapters, and Fn/FnMut/FnOnce closures effectively.
---

# Rust Collections, Iterators & Closures

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Core`

## 1. Objective

Enable AI agents to choose the right standard collection, write allocation-minimal iterator pipelines, and understand closure capture traits (`Fn`, `FnMut`, `FnOnce`) and `move` closures.

## 2. When to Use

- Choosing between `Vec<T>`, `VecDeque<T>`, `HashMap<K, V>`, `BTreeMap<K, V>`, and `HashSet<T>`.
- Transforming, filtering, folding, or collecting sequences without intermediate `Vec` allocations.
- Accepting callbacks or predicates in generic functions (`F: Fn(...)`, `FnMut`, `FnOnce`).
- Updating map entries in-place with the `Entry` API (`map.entry(k).or_insert(...)`).

## 3. Core Concepts

- **Collection Selection:**
  - `Vec<T>`: contiguous, cache-friendly default sequence; pre-size with `Vec::with_capacity(n)` when upper bound is known.
  - `BTreeMap<K, V>` / `BTreeSet<T>`: deterministic sorted order (`Ord`), range queries, no hashing overhead.
  - `HashMap<K, V>` / `HashSet<T>`: average $O(1)$ lookup (`Eq + Hash`); non-deterministic iteration order.
- **Lazy Iterators:** `iter()` (borrows `&T`), `iter_mut()` (borrows `&mut T`), and `into_iter()` (consumes `T`). Adapters (`map`, `filter`, `flat_map`, `take`) do zero work until a consumer (`collect`, `sum`, `fold`, `for_each`, `find`, `any`) drives them.
- **Closure Traits:**
  - `FnOnce`: consumes captured variables; callable at least once (every closure implements `FnOnce`).
  - `FnMut`: mutates captured variables (`&mut`); callable multiple times.
  - `Fn`: only reads captured variables (`&`); callable concurrently/repeatedly.
- **`move` Closures:** Force ownership transfer of captured bindings into the closure (required when the closure outlives the current stack frame, e.g., threads or returned closures).

## 4. Engineering Principles

- **Zero-Allocation Pipelines:** Prefer chained iterator combinators over manual index loops or intermediate `.collect()` calls.
- **Bounds-Safe Access:** Never index `vec[i]` without bounds guarantees; use `.get(i)` or slice iteration (`for item in &items`).
- **Single-Lookup Map Updates:** Use `map.entry(key).or_insert_with(...)` instead of `contains_key` + `insert`.
- **Least-Restrictive Closure Bounds:** Accept `FnOnce` or `FnMut` rather than `Fn` whenever shared immutability is not required.

## 5. Implementation Guidelines

1. Default to `Vec<T>` for sequences and `BTreeMap` when deterministic key order is needed; use `HashMap` for large unordered lookups.
2. Pre-allocate with `with_capacity` when element count is known upfront.
3. Chain `.iter().copied().filter(...).map(...)` and terminate with a single consumer (`sum`, `collect`, `fold`).
4. Use `map.entry(key).or_default()` to accumulate or group items in one lookup.

## 6. Code Examples

### Correct Implementation

```rust
use std::collections::BTreeMap;

/// Deterministic word-frequency counter using `BTreeMap::entry`.
pub fn count_words<'a>(words: impl IntoIterator<Item = &'a str>) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for word in words {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// Zero-intermediate-allocation pipeline filtering and summing even squares.
pub fn sum_even_squares(values: &[i64]) -> i64 {
    values
        .iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .sum()
}

/// Generic helper taking the least restrictive closure bound (`FnMut`).
pub fn apply_while<T, F>(items: &[T], mut predicate: F) -> Vec<&T>
where
    F: FnMut(&T) -> bool,
{
    items.iter().take_while(|item| predicate(item)).collect()
}
```

### Incorrect Implementation

```rust
use std::collections::HashMap;

// Anti-pattern: double lookup + intermediate Vec allocation.
pub fn count_and_sum_bad(words: &[&str], nums: &[i64]) -> (HashMap<String, usize>, i64) {
    let mut counts = HashMap::new();
    for &w in words {
        if counts.contains_key(w) {
            *counts.get_mut(w).unwrap() += 1;
        } else {
            counts.insert(w.to_string(), 1);
        }
    }
    let evens: Vec<i64> = nums.iter().copied().filter(|n| n % 2 == 0).collect();
    let total: i64 = evens.into_iter().map(|n| n * n).sum();
    (counts, total)
}
```

### Why Different

The correct implementation eliminates the double map lookup via `.entry()`, avoids unnecessary `String` clones by borrowing `&'a str`, uses `BTreeMap` for deterministic ordering, and fuses `filter` + `map` + `sum` with zero heap allocations.

### Practical Example

```rust
use std::collections::HashMap;

pub fn group_by_key<T, K, F>(items: Vec<T>, mut key_fn: F) -> HashMap<K, Vec<T>>
where
    K: Eq + std::hash::Hash,
    F: FnMut(&T) -> K,
{
    let mut grouped: HashMap<K, Vec<T>> = HashMap::with_capacity(items.len());
    for item in items {
        let key = key_fn(&item);
        grouped.entry(key).or_default().push(item);
    }
    grouped
}

pub fn top_n_labels(counts: &[(String, usize)], limit: usize) -> Vec<&str> {
    let mut refs: Vec<(&str, usize)> = counts.iter().map(|(s, c)| (s.as_str(), *c)).collect();
    refs.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    refs.into_iter().take(limit).map(|(s, _)| s).collect()
}
```

## 7. Anti-patterns

- **Intermediate `.collect::<Vec<_>>()` Between Adapters:** Collecting into a temporary `Vec` only to call `.into_iter().map(...)` wastes heap allocations.
- **`contains_key` Followed by `insert` / `get_mut`:** Performs two hash/tree lookups; use `.entry(k)` instead.
- **Unchecked Indexing (`items[i]`):** Panics on empty or short slices; iterate directly or use `.get(i)`.
- **Over-constraining Closures to `Fn`:** Requiring `F: Fn(T) -> U` when `FnMut` or `FnOnce` suffices prevents callers from passing stateful or moving closures.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Sequential contiguous storage | `Vec<T>` | Cache-local, minimal overhead. |
| Deterministic sorted map / range queries | `BTreeMap<K, V>` | Reproducible iteration order, $O(\log n)$. |
| Fast unordered key-value lookup | `HashMap<K, V>` | Average $O(1)$ lookup with `Eq + Hash`. |
| Closure called once / consumes state | `FnOnce` | Maximum caller flexibility. |
| Closure mutates captured state in a loop | `FnMut` | Allows stateful predicates/accumulators. |

## 9. Verification

```powershell
cargo check --all-targets
cargo clippy --all-targets -- -D warnings
cargo test
```

## 10. References

- [The Rust Programming Language — Ch. 8: Common Collections](https://doc.rust-lang.org/book/ch08-00-collections.html)
- [The Rust Programming Language — Ch. 13: Iterators and Closures](https://doc.rust-lang.org/book/ch13-00-functional-features.html)
- [Rust by Example — Ch. 9.2: Closures](https://doc.rust-lang.org/stable/rust-by-example/fn/closures.html)
- [std::iter::Iterator — Rust Standard Library](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- [std::collections — Rust Standard Library](https://doc.rust-lang.org/std/collections/index.html)

## 11. Related Skills

- `rust-ownership-borrowing` — Understanding `iter()` vs `iter_mut()` vs `into_iter()` ownership.
- `rust-traits-generics` — Writing generic bounds for `IntoIterator` and `FromIterator`.
- `rust-performance-profiling` — Pre-sizing collections with `with_capacity` and avoiding allocations.
