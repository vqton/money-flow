# Authoritative Sources & Documentation Coverage Matrix

**Verified Date:** `2026-12-07`  
**Target Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable` channel)

---

## 1. Authoritative Source Hierarchy

| Priority | Source | Verified URL | Primary Role |
|---:|---|---|---|
| 1 | **The Rust Programming Language (Book)** | https://doc.rust-lang.org/book/ | Conceptual rules (ownership, lifetimes, traits, concurrency, unsafe) |
| 2 | **Rust by Example (RBE)** | https://doc.rust-lang.org/stable/rust-by-example/ | Practical, runnable language examples (24 chapters) |
| 3 | **Rust Standard Library (`std`)** | https://doc.rust-lang.org/std/ | Exact API signatures, invariants, panic conditions, safety contracts |
| 4 | **The Cargo Book** | https://doc.rust-lang.org/cargo/ | Workspaces, features, resolver, `Cargo.lock`, profiles, testing |
| 5 | **Rust API Guidelines** | https://rust-lang.github.io/api-guidelines/ | Idiomatic naming, interoperability, predictability, flexibility, docs |
| 6 | **Clippy Documentation** | https://doc.rust-lang.org/clippy/ | Lint categories (`correctness`, `suspicious`, `complexity`, `perf`, `pedantic`) |

---

## 2. Rust by Example (24 Chapters) → Skills Mapping

| RBE Ch. | Chapter Title | Mapped Skill(s) | Overlap / Notes |
|---:|---|---|---|
| 1 | Hello World | `rust-fundamentals`, `rust-documentation` | Formatting (`Display`/`Debug`) overlaps Ch. 16 & API Guidelines |
| 2 | Primitives | `rust-types-structs-enums` | Scalar types, tuples, arrays/slices |
| 3 | Custom Types | `rust-types-structs-enums` | `struct`, `enum`, constants |
| 4 | Variable Bindings | `rust-fundamentals` | Mutability, scope, shadowing |
| 5 | Types | `rust-types-structs-enums` | Casting, inference, aliasing |
| 6 | Conversion | `rust-types-structs-enums`, `rust-traits-generics` | `From`/`Into`, `TryFrom`/`TryInto`, `ToString` |
| 7 | Expressions | `rust-fundamentals` | Statement vs expression |
| 8 | Flow of Control | `rust-fundamentals`, `rust-pattern-matching` | `match`, `if let`, `let else` belong in `rust-pattern-matching` |
| 9 | Functions | `rust-fundamentals`, `rust-collections-iterators` | Closures (`Fn`/`FnMut`/`FnOnce`), HOFs, diverging functions |
| 10 | Modules | `rust-modules-crates` | Visibility (`pub`, `pub(crate)`, `pub(super)`), `use` |
| 11 | Crates | `rust-modules-crates` | Library vs binary crates |
| 12 | Cargo | `rust-cargo-dependencies` | Dependencies, conventions, tests, build scripts |
| 13 | Attributes | `rust-fundamentals`, `rust-testing` | `#[cfg]`, `#[allow]`, `#[test]` |
| 14 | Generics | `rust-traits-generics` | Type params, bounds, `where`, phantom types |
| 15 | Scoping rules | `rust-ownership-borrowing`, `rust-lifetimes` | RAII, move/borrow (`15.1–15.3`), lifetimes (`15.4`) |
| 16 | Traits | `rust-traits-generics` | Derive, `dyn`, operator overloading, `Drop`, `Iterator` |
| 17 | `macro_rules!` | `rust-macros` | Declarative macros, DRY, DSLs |
| 18 | Error handling | `rust-error-handling` | `panic!`, `Option`, `Result`, `?`, `Box<dyn Error>` |
| 19 | Std library types | `rust-collections-iterators`, `rust-ownership-borrowing` | `Box`, `Vec`, `String`, `HashMap`, `Rc`/`Arc` |
| 20 | Std misc | `rust-concurrency`, `rust-error-handling` | Threads, channels, `Path`, File I/O, FFI |
| 21 | Testing | `rust-testing` | Unit, doc, integration tests (`dev-dependencies`) |
| 22 | Unsafe Operations | `rust-unsafe` | Raw pointers, `unsafe` blocks/functions |
| 23 | Compatibility | `rust-fundamentals` | Raw identifiers (`r#`), editions |
| 24 | Meta | `rust-documentation` | Rustdoc (`///`, `//!`), doc tests |

---

## 3. Topics Requiring Additional Official Sources (Beyond RBE)

| Gap / Topic | Required Official Source(s) | Target Skill(s) |
|---|---|---|
| Async/await, `Send`/`Sync`, `Mutex`/`RwLock` | Rust Book Ch. 16–17, `std::sync` | `rust-concurrency` |
| Workspaces, resolver v3, feature unification | Cargo Book (Workspaces, Features, Resolver) | `rust-cargo-dependencies` |
| Idiomatic API design, `C-*` checklist | Rust API Guidelines (`C-NAMING`, `C-INTEROP`, `C-COMMON-TRAITS`, `C-DOC`) | `rust-idiomatic-code`, `rust-api-design`, `rust-documentation` |
| Clippy lint levels & anti-patterns | Clippy Docs (`correctness`, `perf`, `pedantic`) | `rust-idiomatic-code`, `rust-performance` |
| Unsafe soundness & invariants | Rust Book Ch. 19.1, Rustonomicon (conceptual safety boundary), `std::ptr` | `rust-unsafe` |
| Security, secret handling, supply chain | Cargo Book (`Cargo.lock`, `cargo audit`/yanked), `std` integer overflow | `rust-security` |
| Layer 3 Architecture patterns (`Clean`, `DDD`, `DI`, `Repository`, `SQLite`, `Transactions`, `Config`) | General software architecture principles + Rust type-system enforcement (traits, generics, ownership, `thiserror`) | `architecture/*` (clearly labeled: general architecture vs Rust-specific rules) |
