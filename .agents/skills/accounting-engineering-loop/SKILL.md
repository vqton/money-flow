---
name: "accounting-engineering-loop"
description: "Adaptive, evidence-driven 6-stage engineering loop (LEARN -> UNDERSTAND -> VALIDATE -> IMPLEMENT -> VERIFY -> REFLECT) for Vietnamese SME accounting software development in D:\\money-flow."
compatibility: "Workspace skill for money-flow / accounting (Rust + Actix Web + SQLx + PostgreSQL + React/TS/Vite)."
metadata:
  project: "accounting (money-flow)"
  version: "1.0.0"
---

# Accounting Engineering Loop

Core philosophy: **THINK FIRST, ACTION NEXT.**  
Operating cycle: **LEARN → UNDERSTAND → VALIDATE → IMPLEMENT → VERIFY → REFLECT**.

## Activation & Usage

- Invoke directly when starting a wave, vertical slice, bug fix, or audit: mention `accounting-engineering-loop` or read `.agents/skills/accounting-engineering-loop/SKILL.md`.
- With `/goal`: run Stages A→F end-to-end; stop at Stage C whenever a material accounting, legal, security, or architectural decision requires owner input.
- Do not modify `.specify/memory/constitution.md`, `AGENTS.md`, `GEMINI.md`, or approved business decisions without explicit owner approval.

---

## Six-Stage Adaptive Cycle

### Stage A — LEARN (Bounded Discovery)
Inspect existing authoritative sources before proposing changes:
- Governance: `.specify/memory/constitution.md`, `AGENTS.md`, `GEMINI.md`, `.agents/rules/`.
- Architecture & prior decisions: `docs/adr/`, `docs/audit/`, `docs/waves/`, `docs/api/openapi.yaml`.
- Real implementation: `src/`, `migrations/{control,client}/`, `tests/`, `frontend/src/`.
- External legal/regulatory sources only when Vietnamese statutory rules require verification; record exact document, article, and effective date.

**Exit condition:** Stop learning once evidence is sufficient to write a defensible plan. Do not explore indefinitely.

### Stage B — UNDERSTAND
Define:
- Business problem, user role, and workflow.
- Functional/non-functional requirements and accounting rules.
- Real current behavior vs. what docs or prior reports claim.
- Affected modules, dependencies, security/tenant boundaries, and data-integrity risks.

### Stage C — VALIDATE (Readiness Gate)
Classify every material finding into one of six categories:
1. **Verified facts** (directly inspected or executed).
2. **Approved business decisions** (explicit owner/chief-accountant sign-off).
3. **Existing implementation behavior** (code/DB reality, even if buggy).
4. **Assumptions** (not yet confirmed).
5. **Unresolved decisions** (require owner input).
6. **External uncertainties** (unverified legal/runtime conditions).

Never silently promote an assumption into an approved business rule. **STOP and ask the owner** if a material accounting, legal, architectural, or destructive decision is unresolved.

### Stage D — IMPLEMENT
Only after Stage C passes:
- Present a concise 3–7-line plan (files, modules, test strategy, exclusions).
- Preserve Unified Modular Monolith ownership (`src/firm/`, `src/accounting_core/`, `src/treasury/`, `src/trading/`, `src/reporting/`, `src/industries/`, `src/ops/`).
- Smallest complete solution; minimal abstractions; no speculative layers or unrequested dependencies.
- Use TDD where applicable. One writer per file during parallel work.
- Never silently change approved accounting policies or posted transactions.

### Stage E — VERIFY
Verify actual behavior with executable evidence:
- Rust: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, plus relevant `#[ignore]`d PostgreSQL integration tests when DB code changes.
- Frontend: `cd frontend; npm test; npm run build` (assert DOM behavior via `renderToStaticMarkup` + mocked queries, never `typeof Component === 'function'`).
- Contracts: verify `docs/api/openapi.yaml` and `frontend/src/api/schema.d.ts` match actual Actix handlers & DTOs.
- Independent review: spawn a read-only reviewer for substantial accounting, security, DB, or architectural changes.
- **3-strike rule:** After 3 unsuccessful attempts at the same failure, STOP and report root cause, evidence, and required owner decision.
- Never count skipped/ignored tests as passed.

### Stage F — REFLECT
Evaluate after each substantial loop:
- What was learned and which assumptions were wrong?
- Which patterns worked and which defects surfaced?
- Which tests should stay permanent and which docs need updating?

Classify durable lessons into: **Project**, **Technical**, **Accounting/Domain**, **Testing/Review**, **Process**. Record verified lessons in existing project docs (or propose rule changes via `/learn` for owner approval). Never claim learning is retained unless written to an accessible repo artifact.

---

## Accounting-Specific Controls (Non-Negotiable)

Protect at all times:
- **Double-entry integrity:** `>=2` lines, non-negative amounts, no dual debit/credit on one line, no zero lines, `SUM(debit) == SUM(credit) > 0`.
- **Zero-float:** `rust_decimal::Decimal` + PostgreSQL `NUMERIC(18,4)` (`serde` string serialization); never `f32`/`f64`.
- **Period locks:** Reject posting/voiding in closed periods with `422 PERIOD_CLOSED` / `CANNOT_VOID_IN_CLOSED_PERIOD`.
- **Immutability & audit:** Never physically delete posted vouchers, lines, or audit logs; use explicit reversal/void with atomic `audit_logs` writes.
- **Subledger-to-GL reconciliation:** Reconcile Cash/Bank, AR (`131`), AP (`331`), and Inventory (`156`) against posted GL vouchers.
- **Tenant isolation:** Firm Control DB (`migrations/control/`) vs. Client Accounting DB (`migrations/client/`); server-derived identity (`GET /api/v1/auth/me`) and `ActiveClient::resolve`; call `queryClient.clear()` on client switch/logout.

**Inventory valuation — NEVER self-approve:**
Do not independently decide (1) moving vs. periodic weighted average, (2) company-wide vs. warehouse-specific cost pool, (3) backdated recalculation, (4) freight/landed-cost allocation, (5) purchase/sales return valuation, (6) negative-stock exceptions, or (7) rounding/precision policy. Keep `docs/waves/wave-10.3-inventory-policy-decisions.md` open until explicit owner sign-off.

---

## Three Knowledge Levels

1. **Permanent:** `.specify/memory/constitution.md`, `AGENTS.md`, `GEMINI.md`, approved ADRs & business decisions (owner approval required to change).
2. **Accumulated:** Verified lessons, review findings, defect patterns, reusable test helpers (reuse first; re-verify if implementation may have changed).
3. **Task:** Current investigation notes, temporary hypotheses, blockers.

---

## Bounded Autonomy & Multi-Agent Governance

- **Autonomous:** Read/inspect repo, research docs, analyze, plan, implement authorized scope, write/run tests, fix defects, update task docs, request independent review.
- **Owner approval required:** Approving accounting/tax/inventory policies, changing architecture, deleting user data/work, destructive DB ops, rewriting Git history, force-pushing, committing/pushing (unless authorized), production deploys, modifying permanent governance rules.
- **Multi-agent:** Parallelize only genuinely independent tasks; one writer per file; main agent reconciles and independently verifies all subagent outputs.

---

## Required Completion Report (Substantial Loops)

1. Executive Summary
2. Repository & Project Baseline
3. Knowledge Acquired
4. Verified Facts vs. Assumptions
5. Requirements & Business Rules
6. Implementation Changes
7. Verification Evidence (exact commands & exit codes)
8. Independent Review Findings
9. Unverified Items
10. Risks & Unresolved Decisions
11. Lessons Learned
12. Proposed Process Improvements
13. Recommended Next Goal

Final status (choose one): **COMPLETE** | **COMPLETE WITH CONDITIONS** | **BLOCKED** | **INCOMPLETE**.
