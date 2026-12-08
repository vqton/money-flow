# AGENTS.md — Using & Maintaining `rust-skills/`

## 1. Purpose
`rust-skills/` is a self-contained, domain-agnostic Rust engineering knowledge base formatted as standard `SKILL.md` modules (YAML frontmatter `name`, `description` + 11 standardized sections defined in [TEMPLATE.md](TEMPLATE.md)).

## 2. How Agents Should Load Skills
- **Core tasks** (ownership, lifetimes, traits, error handling, iterators, modules, macros): load the matching skill under `core/`.
- **Engineering tasks** (idioms, TDD, docs, Cargo, concurrency, performance, security, `unsafe`): load the matching skill under `engineering/`.
- **System / Workspace design** (layering, DDD, DI, repositories, HTTP boundaries, SQLite transactions, 12-factor config, tracing): load the matching skill under `architecture/`.

## 3. Non-Negotiable Rules for Maintainers
1. **Toolchain Baseline:** Target `rustc 1.100.0`, Edition `2024`, `stable` only. Never document nightly-only features as stable.
2. **Domain Neutrality:** Keep all examples and rules 100% project-agnostic. Never embed business-specific domain rules into `rust-skills/`.
3. **Template Compliance:** Every `SKILL.md` must match [TEMPLATE.md](TEMPLATE.md) (`name` matching folder name + all 11 headings). Layer 3 skills must explicitly separate **General Architecture Principles** from **Rust-Specific Implementation Rules**.
4. **Verified Examples Only:** Every `Correct Implementation` and `Practical Example` snippet must compile cleanly under `rustc --edition 2024 -D warnings` (and pass if `#[cfg(test)]`).
5. **Valid Cross-References:** Any `rust-*` skill cited under `## 11. Related Skills` must exist in `core/`, `engineering/`, or `architecture/`.
