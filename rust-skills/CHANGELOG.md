# Changelog

## [1.0.0] — 2026-12-07

### Added
- **Phase 0–1:** Verified `rustc 1.100.0` / `cargo 1.100.0` / `clippy 0.1.100` / `rustfmt 1.11.0-stable` (Edition `2024`) and cataloged official Rust documentation in `sources/SOURCES.md`.
- **Phase 2:** Defined 3-layer, 26-skill consolidated taxonomy in `ARCHITECTURE.md` and 11-section standard in `TEMPLATE.md`.
- **Phase 3:** Created 10 Layer 1 (`core/`) skills and verified all extracted examples with `rustc --edition 2024 -D warnings`.
- **Phase 4:** Created 8 Layer 2 (`engineering/`) skills and verified all extracted examples (including `#[cfg(test)]` suites).
- **Phase 5:** Created 8 Layer 3 (`architecture/`) skills separating General Architecture Principles from Rust-Specific Implementation Rules, verified with `rustc --edition 2024 -D warnings`.
- **Phase 6–7:** Fixed 5 broken cross-references in `## 11. Related Skills`, validated 52/52 example files (`0` errors, `0` warnings), and published `README.md`, `AGENTS.md`, `validation/test-results.md`, and `validation/quality-report.md`.
