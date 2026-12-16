---
name: ui-review
description: Audit existing accounting webapp GUI against the Vietnamese Accounting Service Provider UI Standard. Use before UI redesign, frontend refactoring, or production readiness review.
---

# UI Review Skill

## Objective

Review existing GUI objects against:

docs/ui-standards/accounting-ui-standard.md

Evaluate from the perspective of:
- Vietnamese Chief Accountant with 20+ years of production experience.
- Accounting service provider operations.
- Application security and client database isolation.
- Production UX and frontend engineering.

## Execution Rules

1. THINK FIRST. ACTION NEXT.
2. Inspect the current repository before making assumptions.
3. Use the current workspace directory as the project root.
4. Preserve existing project identity and user changes.
5. Do not modify source code during audit.
6. Do not invent accounting or legal requirements.
7. Record evidence for every material finding.
8. Separate confirmed defects from recommendations.

## Phase 1 — Discovery

Inventory:
- Routes and pages.
- Layouts and navigation.
- Components.
- Forms and tables.
- Dashboards.
- Accounting workflows.
- Client context mechanisms.
- Role and permission handling.
- API interactions.
- Existing UI tests.

## Phase 2 — Context Mapping

For every GUI object, identify:

- GUI Object.
- Workspace.
- User Role.
- Client Context.
- Database Context.
- Accounting Regime.
- Permission.
- Business Workflow.
- UI Standard Reference.
- Test Coverage.

## Phase 3 — Review

Evaluate:
- Accounting correctness.
- Vietnamese localization.
- Client isolation.
- Accounting regime handling.
- Usability.
- Accessibility.
- Error handling.
- Production reliability.
- Consistency.

## Phase 4 — Findings

Classify findings:

- Critical: security, data leakage, incorrect posting or material accounting risk.
- High: broken business workflow or significant accounting control issue.
- Medium: usability, validation or consistency issue.
- Low: visual polish or minor improvement.

Every finding must include:
- Finding ID.
- Affected GUI object.
- Severity.
- Evidence.
- Expected behavior.
- Actual behavior.
- Risk.
- Recommended correction.
- Acceptance criteria.

## Phase 5 — Deliverables

Create:

docs/ui-reviews/
- inventory.md
- review-report.md
- findings.md
- recommendations.md

Do not implement fixes unless explicitly requested.

## Final Gate

Reconcile the inventory against the actual routes and components.

Identify unreviewed objects and missing evidence.

Do not claim full coverage without evidence.
