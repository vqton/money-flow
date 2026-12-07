# ADR-0003: Server-Derived Identity (`created_by` / `actor`)

**Date:** `2026-12-07`  
**Status:** Accepted (Design Constraint for Clean Restart)

## Context
`.env.example` defines `JWT_SECRET`, and the legacy prototype (`legacy/backend-bd7c642`) accepted client-supplied `created_by` and `actor` values without server-side JWT enforcement.

## Decision
1. All `created_by`, `posted_by`, `voided_by`, and `actor` audit fields in the clean-restart implementation (`src/`) **must** be derived exclusively from verified server-side JWT authentication context (`auth.rs` role extractors), never from HTTP request bodies.
2. Enforcing server-derived identity and RBAC/SoD is scheduled at the top of the roadmap (`P0-07` in [ROADMAP.md](../ROADMAP.md)) before any domain module endpoints are exposed.

## Consequences
- Prevents identity spoofing in `audit_logs` and Segregation of Duties (`SoD`) checks by design from Day 1.
- Every new HTTP route must declare an explicit auth/role extractor requirement (`AGENTS.md` §5).
