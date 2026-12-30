# Specification Quality Checklist: FAST Business Online COA & Opening Cutover UI

**Purpose**: Validate specification completeness and quality before planning  
**Created**: 2026-12-30  
**Feature**: [spec.md](file:///d:/money-flow/specs/021-fast-business-coa-and-opening-ui/spec.md)

## Content Quality

- [x] Aligned with [accounting-ui-standard.md](file:///d:/money-flow/.agents/rules/accounting-ui-standard.md) & `GEMINI.md §4` (zero-float `BigInt`, date-aware period lock, server-derived roles, no silent sample fallback, precomputed `_rowKey`)
- [x] Consumes verified `019` and `020` backend APIs without backend changes
- [x] All mandatory sections completed

## Requirement Completeness

- [x] No `[NEEDS CLARIFICATION]` markers remain
- [x] Requirements are testable and unambiguous
- [x] Success criteria include Vitest DOM behavioral tests, `npm run build`, and live browser verification
