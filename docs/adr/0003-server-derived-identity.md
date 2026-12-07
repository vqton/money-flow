# ADR-0003: Server-Derived Identity (`created_by` / `actor`)

**Date:** `2026-12-07`  
**Status:** Accepted (Implementation Deferred to P0 Backlog)

## Context
`.env.example` defines `JWT_SECRET`, while `AGENTS.md` §10 notes that historical endpoints accepted client-supplied `created_by` and `actor` values without server-side JWT/mTLS enforcement.

## Decision
1. All `created_by`, `posted_by`, `voided_by`, and `actor` audit fields **must** be derived exclusively from the verified server-side authentication context (`backend/src/auth.rs` role extractors), never from HTTP request bodies.
2. Existing unauthenticated or client-attributed endpoints are marked **not for production use** until JWT/RBAC middleware enforcement is completed (tracked as P0 in `docs/plan/TASKS.md`).

## Consequences
- Prevents identity spoofing in `audit_logs` and Segregation of Duties (`SoD`) checks.
- Existing `backend/` HTTP handlers cannot be deployed to production until this P0 task is closed.
