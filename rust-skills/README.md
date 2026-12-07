# Rust Skills Library

A reusable, domain-agnostic library of **26 production-quality `SKILL.md` guides** enabling AI coding agents to write idiomatic, safe, testable, and cleanly architected Rust (**`rustc 1.100.0`**, **Edition `2024`**, **`stable`**).

---

## Structure

```text
rust-skills/
├── ARCHITECTURE.md          # 3-layer taxonomy & dependency graph
├── TEMPLATE.md              # Standard 11-section SKILL.md format
├── AGENTS.md                # AI agent usage & maintenance rules
├── CHANGELOG.md             # Release history
├── sources/SOURCES.md       # Authoritative Rust documentation map
├── core/                    # Layer 1: 10 Core language skills (P0)
├── engineering/             # Layer 2: 8 Engineering practice skills (P1)
├── architecture/            # Layer 3: 8 Architecture & boundary skills (P2)
└── validation/
    ├── examples/            # 52 standalone rustc-verified Rust files
    ├── test-results.md      # Exact rustc / test execution results
    └── quality-report.md    # Cross-skill quality audit report
```

---

## Skills Catalog (`26` Skills)

### Layer 1: Core (`core/`, `10` Skills)
1. [rust-fundamentals](core/rust-fundamentals/SKILL.md)
2. [rust-ownership-borrowing](core/rust-ownership-borrowing/SKILL.md)
3. [rust-lifetimes](core/rust-lifetimes/SKILL.md)
4. [rust-types-structs-enums](core/rust-types-structs-enums/SKILL.md)
5. [rust-pattern-matching](core/rust-pattern-matching/SKILL.md)
6. [rust-traits-generics](core/rust-traits-generics/SKILL.md)
7. [rust-error-handling](core/rust-error-handling/SKILL.md)
8. [rust-collections-iterators](core/rust-collections-iterators/SKILL.md)
9. [rust-modules-crates](core/rust-modules-crates/SKILL.md)
10. [rust-macros](core/rust-macros/SKILL.md)

### Layer 2: Engineering (`engineering/`, `8` Skills)
1. [rust-idiomatic-code](engineering/rust-idiomatic-code/SKILL.md)
2. [rust-testing](engineering/rust-testing/SKILL.md)
3. [rust-documentation](engineering/rust-documentation/SKILL.md)
4. [rust-cargo-dependencies](engineering/rust-cargo-dependencies/SKILL.md)
5. [rust-concurrency](engineering/rust-concurrency/SKILL.md)
6. [rust-performance](engineering/rust-performance/SKILL.md)
7. [rust-security](engineering/rust-security/SKILL.md)
8. [rust-unsafe](engineering/rust-unsafe/SKILL.md)

### Layer 3: Architecture (`architecture/`, `8` Skills)
1. [rust-clean-architecture](architecture/rust-clean-architecture/SKILL.md)
2. [rust-domain-driven-design](architecture/rust-domain-driven-design/SKILL.md)
3. [rust-dependency-injection](architecture/rust-dependency-injection/SKILL.md)
4. [rust-repository-pattern](architecture/rust-repository-pattern/SKILL.md)
5. [rust-api-design](architecture/rust-api-design/SKILL.md)
6. [rust-sqlite-transactions](architecture/rust-sqlite-transactions/SKILL.md)
7. [rust-configuration](architecture/rust-configuration/SKILL.md)
8. [rust-observability](architecture/rust-observability/SKILL.md)

---

## Authoritative Sources

See [sources/SOURCES.md](sources/SOURCES.md) for the official Rust documentation baseline (The Rust Programming Language, Rust by Example, Rust Standard Library, The Cargo Book, Rust API Guidelines, Clippy Documentation).
