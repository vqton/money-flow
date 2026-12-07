# ADR-0003: Server-Derived Identity (`created_by` / `actor`)

**Date:** `2026-12-07`  
**Status:** Accepted (Design Constraint for Clean Restart)

## Context
The legacy prototype (`legacy/backend-bd7c642`) accepted client-supplied `created_by` and `actor` values without server-side session enforcement. Under [ADR-0009](0009-hybrid-architecture.md), authentication uses Argon2id + server-side sessions persisted in `registry.db` (superseding JWT).

## Decision
1. All `created_by`, `posted_by`, `voided_by`, and `actor` audit fields in the clean-restart implementation **must** be derived exclusively from verified server-side session context stored in `registry.db`, never from HTTP request bodies or device clocks.
2. Enforcing server-derived identity and RBAC/SoD is scheduled at `P1` (Foundation) in [ROADMAP.md](../ROADMAP.md) before any domain module endpoints are exposed.

## Consequences
- Prevents identity spoofing in `audit_logs` and Segregation of Duties (`SoD`) checks by design from Day 1.
- Every new HTTP route must declare an explicit auth/role extractor requirement (`AGENTS.md` §5).
