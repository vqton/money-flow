# Rust Skills Library — Architecture & Implementation Plan

**Toolchain Baseline:** `rustc 1.100.0` (Edition `2024`, `stable`)  
**Format:** `SKILL.md` (YAML frontmatter `name`, `description` + 11 standardized Markdown sections; compatible with Antigravity / Codex / Claude skill loaders).

---

## 1. Consolidated Skills Taxonomy (`26` Skills Across `3` Layers)

Per §5 (*"Do not force every topic into a separate skill if the topics are too small or strongly related"*), closely coupled topics are consolidated to eliminate duplication:

### Layer 1: Rust Core (`core/`, Priority P0 — `10` Skills)
1. `rust-fundamentals` — Bindings, mutability, shadowing, expressions, control flow, functions, attributes, editions.
2. `rust-ownership-borrowing` — Ownership, move/copy, shared/mutable borrows, interior mutability (`Cell`/`RefCell`), `Rc`/`Arc`.
3. `rust-lifetimes` — Lifetime elision, explicit annotations, struct lifetimes, `'static`, HRTBs.
4. `rust-types-structs-enums` *(consolidates `rust-types` + `rust-structs-enums`)* — Primitives, `struct`, `enum`, newtype pattern, `From`/`Into`/`TryFrom`.
5. `rust-pattern-matching` — `match`, exhaustiveness, `if let`, `let else`, destructuring, guards.
6. `rust-traits-generics` — Generics, trait bounds, `where`, static (`impl Trait`) vs dynamic (`dyn Trait`), orphan rule, `Drop`.
7. `rust-error-handling` — `Result`/`Option`, `?`, `thiserror` vs `anyhow`, recoverable errors vs `panic!`.
8. `rust-collections-iterators` *(consolidates `rust-collections-iterators` + `rust-closures`)* — `Vec`, `HashMap`, `BTreeMap`, slices, `Iterator`, closures (`Fn`/`FnMut`/`FnOnce`).
9. `rust-modules-crates` — `mod`, `pub` visibility, `use` re-exports, library vs binary crates.
10. `rust-macros` — `macro_rules!`, hygiene, repetition, when NOT to write macros.

### Layer 2: Rust Engineering (`engineering/`, Priority P1 — `8` Skills)
1. `rust-idiomatic-code` — API Guidelines checklist, Clippy lints, zero-cost clarity, avoiding clones/allocations.
2. `rust-testing` — TDD (Red-Green-Refactor), unit/integration/doc tests, `proptest`, test isolation.
3. `rust-documentation` — `///` & `//!`, doc examples, `# Errors`/`# Panics`/`# Safety`, `cargo doc`.
4. `rust-cargo-dependencies` *(consolidates `rust-cargo` + `rust-dependency-management`)* — Workspaces, resolver v3, feature flags, `Cargo.lock`, minimal deps.
5. `rust-concurrency` — Threads, `Send`/`Sync`, channels, `Mutex`/`RwLock`, Tokio async boundaries.
6. `rust-performance` — Allocation awareness, borrowing vs cloning, iterator fusion, `#[inline]`, benchmarking discipline.
7. `rust-security` — Integer overflow, `Zeroize`/secret hygiene, SQL parameterization, input validation, supply-chain hygiene.
8. `rust-unsafe` — Soundness invariants, `// SAFETY:` comments, raw pointers, minimizing unsafe surface.

### Layer 3: Rust Architecture (`architecture/`, Priority P2 — `8` Skills)
*(Each Layer 3 skill explicitly separates **General Architecture Principles** from **Rust-Specific Implementation Rules**.)*
1. `rust-clean-architecture` *(consolidates `rust-clean-architecture` + `rust-application-architecture`)* — Dependency rule, pure domain crates vs I/O adapters, composition root.
2. `rust-domain-driven-design` — Entities, value objects (newtypes), aggregates, domain invariants, zero-I/O domain.
3. `rust-dependency-injection` — Generic static dispatch vs `Arc<dyn Trait>` dynamic dispatch, constructor injection.
4. `rust-repository-pattern` — Trait ports in `app`, concrete DB adapters in `store`, avoiding leaky abstractions.
5. `rust-api-design` — HTTP/REST DTO boundaries, anti-corruption `ApiError` mapping, validation order, idempotency.
6. `rust-sqlite-transactions` *(consolidates `rust-sqlite` + `rust-transaction-management`)* — `rusqlite`, `WAL`, `synchronous=FULL`, `foreign_keys=ON`, `BEGIN IMMEDIATE`, single writer actor, backup API.
7. `rust-configuration` — 12-factor typed env config (`from_env()`), fail-fast validation, no hardcoded secrets.
8. `rust-observability` *(consolidates `rust-observability` + `rust-logging`)* — `tracing` spans/events, structured fields, `EnvFilter`, zero `println!` in libraries/services.

---

## 2. Dependency Graph Between Layers
- `core/*` → self-contained (cross-references within `core/*`).
- `engineering/*` → builds on `core/*` (`rust-testing` → `rust-error-handling`, `rust-traits-generics`; `rust-concurrency` → `rust-ownership-borrowing`, `rust-lifetimes`).
- `architecture/*` → builds on `core/*` + `engineering/*` (`rust-clean-architecture` → `rust-modules-crates`, `rust-traits-generics`, `rust-idiomatic-code`).

---

## 3. Quality Gates (`Phase 3–7`)
1. Every skill follows [TEMPLATE.md](TEMPLATE.md) (11 mandatory sections + YAML frontmatter).
2. Every code example in `core/` and `engineering/` is compiled/verified in `rust-skills/validation/examples/` (`rustc` / `cargo test` / `clippy`).
3. Cross-skill links, source URLs, and `rust-skills/validation/quality-report.md` pass Phase 6 checks.
