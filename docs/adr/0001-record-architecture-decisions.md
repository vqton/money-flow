# ADR-0001: Record Architecture Decisions

**Date:** `2026-12-07`  
**Status:** Accepted

## Context
`CODE_QUALITY_STANDARD.md` requires significant architectural choices to be documented in `docs/adr/`, whereas `docs/decisions.md` previously held ad-hoc decisions (`D0`–`D6`).

## Decision
1. Store formal Architecture Decision Records (ADRs) under `docs/adr/` using zero-padded sequential filenames (`0001-...`, `0002-...`).
2. Keep `docs/decisions.md` as the master decision index linking to `docs/adr/` and recording operational conflict-resolution decisions (`D5`+).

## Consequences
- Satisfies `CODE_QUALITY_STANDARD.md` §2 without breaking existing references to `docs/decisions.md`.
