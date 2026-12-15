# ACCOUNTING — Rust CLI Product Specification & Implementation Prompts

**Status:** Proposed baseline — repository discovery and product-owner approval required before implementation.  
**Role:** Principal Rust Software Engineer / Technical Lead  
**Project identity:** `accounting` — preserve existing identity, working tree and user changes.  
**Purpose:** Build a secure, auditable CLI suite for a company providing accounting services to multiple client businesses.

---

# 0. Mandatory Agent Instructions

Read this entire document before acting.

## Phase 0 is strictly read-only

1. Treat the current working directory as the `accounting` repository root. Do not search the entire machine for another copy.
2. Read `AGENTS.md`, README, architecture documents, contribution instructions and CI configuration.
3. Inspect Git status and history. Preserve all uncommitted changes. Never reset, clean, overwrite or reformat unrelated files.
4. Map the Rust workspace, binaries, crates, edition/MSRV, dependencies, features, database, migrations, API, application/domain services, authentication, authorization, tenant/client model, audit, logging, jobs, storage, configuration, deployment and tests.
5. Run only safe existing baseline checks. Record exact commands, exit codes and duration. Do not run commands that reset data, seed, migrate or mutate state.
6. Map every command in this specification as `EXISTS`, `PARTIAL`, `MISSING`, `CONFLICT` or `NOT APPLICABLE`, with evidence.
7. Compare viable implementation options and recommend the smallest safe first vertical slice.
8. Produce a discovery report and STOP for approval.

**Do not create or modify files, add dependencies, change configuration/schema, run migrations or implement code during Phase 0.**

## Engineering rules

- THINK FIRST; inspect evidence; compare alternatives; then act.
- TDD: write a failing test before implementation for each behavior.
- Prefer existing repository patterns and dependencies. Avoid speculative frameworks and abstractions.
- CLI is a thin adapter. Reuse the same application use cases/domain rules as Web UI and background workers.
- No direct database writes from CLI handlers.
- No arbitrary production SQL console.
- Fail closed on authorization, tenant scope, ambiguous targets and safety checks.
- Mutations require validation, authorization, audit and appropriate idempotency/concurrency controls.
- Never claim success without verifying the outcome.
- Small vertical slices; test, inspect diff, reconcile and review after each.
- No production data changes, deployment, destructive operation or dependency/schema change without explicit approval.
- Record ADRs for material decisions: evidence, alternatives, trade-offs, decision and consequences.

---

# 1. Product Context, Goals and Boundaries

The accounting-service firm manages multiple client companies. Internal accountants may serve multiple clients, but client data must remain isolated.

Each client may have separate:

- Legal identity and tax information.
- Accounting policies and fiscal periods.
- Vouchers and accounting documents.
- Users and permissions.
- Service deadlines and contractual commitments.
- Data-retention and legal-hold obligations.
- Branches, departments and warehouses where supported.

## Goals

- Discoverable, predictable and scriptable operations.
- Safe multi-client administration and operational oversight.
- Reuse authoritative application services and server-side authorization.
- Stable human and JSON output, exit codes and error semantics.
- Auditability, dry-run, approvals, idempotency and reconciliation.
- Diagnostics, backup verification and reliable recovery.
- Reduce repetitive work without replacing professional accounting judgment.

## Non-goals

- Reimplement accounting rules in CLI.
- Replace Web UI for routine bookkeeping, voucher entry, review/approval or reports.
- Bypass application services to write database tables.
- Replace the existing identity provider without a justified architecture decision.
- Expose arbitrary SQL, shell execution or filesystem deletion.
- Silently delete or modify posted accounting records.
- Print passwords, tokens, keys, connection strings or unnecessary client data.
- Assume a database, queue, scheduler, storage provider or deployment topology before discovery.

## Personas

| Persona | Typical scope |
|---|---|
| System Administrator | Platform health, configuration, users, backup/restore |
| Operations Manager | Client portfolio, assignments, workload, deadlines |
| Chief Accountant | Period/closing oversight, accounting exceptions |
| Senior/General Accountant | Assigned-client operational checks |
| Reviewer/Approver | Explicitly assigned review/approval actions |
| Auditor | Scoped read-only evidence |
| Developer | Local build, tests, migrations in dev/test |
| CI service identity | Narrow non-interactive automation |

Role alone must not grant access to all clients. Effective access combines role, membership, client scope, action, environment and approval policy.

---

# 2. Command Surfaces and Tree

Prefer one operator-facing executable, `accounting`, plus standard Cargo/repository scripts for development.

A separate `accounting-dev` binary is allowed only if discovery proves it useful and it is excluded from production packaging.

Do not duplicate Cargo, Make, justfile or CI tasks.

```text
accounting
├── org
├── client
├── user
├── role
├── access
├── assignment
├── period
├── closing
├── import
├── migration
├── document
├── service
├── sla
├── audit
├── compliance
├── system
├── db
├── cache
├── queue
├── scheduler
├── logs
├── storage
├── security
├── config
└── version
```

Developer workflows should normally use verified project commands such as:

- `cargo fmt`
- `cargo clippy`
- `cargo test`
- `cargo check`
- `cargo build`

Use actual workspace package names and supported feature combinations.

---

# 3. Global CLI Contract

## 3.1 Global options

| Option | Required semantics |
|---|---|
| `-h, --help` | Contextual help and examples |
| `-V, --version` | CLI version and safe build revision |
| `--config PATH` | Explicit configuration file, validated |
| `--profile NAME` | Explicit environment profile |
| `--client ID` | Required client scope for applicable commands |
| `--output text\|json` | Stable output format |
| `--quiet`, `--verbose` | Control nonessential detail; never hide errors |
| `--no-color` | Disable color |
| `--dry-run` | Truly no business mutation or queued side effect |
| `--yes` | May acknowledge low/medium-risk prompts only; never bypass high-risk approval |
| `--request-id ID` | Correlation/idempotency reference where supported |
| `--timeout DURATION` | Bounded operation timeout |

Reject unsupported or meaningless flags rather than silently ignoring them.

Do not accept secrets as command-line arguments because process lists and shell history may expose them.

## 3.2 Output contract

Human output should include:

- Concise result.
- Environment and client scope.
- Relevant identifiers.
- Counts and warnings.
- Next steps.
- Request ID.

JSON output:

- Valid JSON on stdout only.
- Diagnostics on stderr.
- Stable schema version.
- No banners or progress text.
- No secrets or unnecessary personal/financial data.

Suggested envelope:

```json
{
  "schema_version": "1",
  "command": "client.list",
  "status": "success",
  "data": [],
  "meta": {
    "request_id": "opaque-id",
    "environment": "staging",
    "generated_at": "RFC3339 timestamp"
  },
  "warnings": []
}
```

## 3.3 Exit codes

| Code | Meaning |
|---:|---|
| 0 | Success |
| 1 | General operational failure |
| 2 | Invalid arguments/usage |
| 3 | Authentication/authorization failure |
| 4 | Not found or scope mismatch |
| 5 | Validation failed; no mutation |
| 6 | Conflict/concurrency/stale version |
| 7 | Dependency unavailable/timeout |
| 8 | Partial completion; inspect details |
| 9 | Approval/safety interlock required |
| 10 | Internal software error |

Keep this mapping stable.

Errors should expose a safe error code/message, retryability and request ID. Do not expose stack traces by default.

## 3.4 Pagination, dates and interactivity

- Lists support bounded `--limit`, opaque `--cursor`, validated filters and explicit sorting where meaningful.
- Never make a truncated result look complete; return `has_more` or equivalent.
- Use ISO-8601 dates and explicit timezone semantics.
- Detect terminal/non-terminal execution.
- CI must work non-interactively.
- Missing required input fails; never guess.
- A timeout does not prove failure. Query operation status before retry.
- Long-running tasks return durable operation IDs and expose status/inspect commands.

## 3.5 Configuration and identity

- Verify the existing authentication provider and reuse it.
- Do not create a parallel identity system.
- Prefer short-lived credentials and existing machine identity support.
- Configuration precedence must be documented and deterministic.
- Show effective environment/profile before mutations.
- Never silently fall back to another environment.
- `config show` must redact secrets.
- Server/application boundary performs authorization on every request.
- Tenant/client scope must be enforced server-side, not trusted from CLI flags alone.

## 3.6 Risk classification

| Level | Examples | Controls |
|---|---|---|
| R0 | Help, version, local read-only checks | Basic local safety |
| R1 | List, show, status, logs | Authentication, authorization, scope |
| R2 | Validate, preview, low-impact reversible change | Validation, audit, preview |
| R3 | Client lifecycle, assignment, period transition | Explicit target, authorization, audit, confirmation, concurrency |
| R4 | Production restore/migration, bulk import, period lock | Plan/dry-run, environment interlock, independent approval, backup/recovery, confirmation, audit, post-reconciliation |

`--yes` never bypasses R4 approval.

No generic deletion of posted accounting data. Use approved reversal/cancellation/archival workflows.

Bulk operations must show target counts and exclusions.

Mutations should be idempotent or reject ambiguous retries. Use optimistic concurrency/version checks.

## 3.7 Audit events

For mutations record:

- Event ID and timestamp.
- Actor/type.
- Command and CLI version.
- Environment.
- Tenant/client.
- Resource.
- Safe before/after summary.
- Reason/ticket where required.
- Request/idempotency ID.
- Result and failure category.

Never log credentials, document bodies or unnecessary personal data.

CLI cannot edit or erase audit history.

---

# 4. Command Specifications

Every command must map to an existing use case/API or an explicitly approved application-layer capability.

For each command, document:

- Arguments.
- Output.
- Permission.
- Client scope.
- Risk.
- Validation.
- Side effects.
- Audit.
- Idempotency.
- Concurrency.
- Retryability.
- Tests.

## 4.1 Organization — `accounting org`

| Command | Purpose | Risk |
|---|---|---|
| `org list` | List organizations if platform is multi-organization | R1 |
| `org show <org-id>` | Show permitted organization profile | R1 |
| `org create` | Create organization if onboarding supports it | R3 |
| `org update <org-id>` | Update permitted metadata | R3 |

Distinguish service-provider organization from client company.

Enforce platform-level scope. Validate legal identity with existing domain rules.

Immutable identity corrections need a controlled workflow. Never reveal secrets.

## 4.2 Client lifecycle — `accounting client`

Commands:

- `client list [filters]`
- `client show <client-id>`
- `client create`
- `client update <client-id>`
- `client activate <client-id>`
- `client suspend <client-id>`
- `client archive <client-id>`
- `client switch <client-id>`

`client switch` is a local context convenience only; it does not grant access.

Profile may include:

- Legal name.
- Tax identifier.
- Address.
- Entity type.
- Accounting regime.
- Fiscal year.
- Currency.
- Timezone.
- Branches.
- Contract/service dates.
- Status.

Validate through existing versioned domain rules. Do not hardcode regulatory interpretations.

Activation requires onboarding prerequisites.

Suspension must show impact on access, jobs and pending work. It does not delete data.

Archive requires retention/legal-hold checks, export/backup policy and approval. Archive is not physical deletion.

All lifecycle changes are audited and concurrency-safe.

## 4.3 User — `accounting user`

Commands:

- `user list`
- `user show <user-id>`
- `user create`
- `user update <user-id>`
- `user disable <user-id>`
- `user enable <user-id>`
- `user reset-password <user-id>`
- `user unlock <user-id>`
- `user sessions <user-id>`

Use the existing identity provider.

Protect the last active administrator.

Distinguish disabled, locked, invited and retained states.

Disabling a user must report assigned work and require explicit reassignment where appropriate.

Never expose password hashes, reset tokens or MFA secrets.

Password reset must trigger a secure reset workflow; never print a temporary password or token.

## 4.4 Roles — `accounting role`

Commands:

- `role list`
- `role show <role>`
- `role permissions <role>`
- `role assign <user-id> <role>`
- `role revoke <user-id> <role>`

Use the actual RBAC/ABAC model.

Role is not client membership.

Reserved roles cannot be casually edited.

Privileged grants require stronger controls.

Provide effective-permission inspection.

Candidate roles:

- System Administrator.
- Operations Manager.
- Chief Accountant.
- Senior/General Accountant.
- Tax Accountant.
- Reviewer.
- Approver.
- Auditor.

Validate these roles against the actual product.

## 4.5 Client access — `accounting access`

Commands:

- `access inspect <user-id> --client <id>`
- `access grant <user-id> --client <id> --role <role>`
- `access revoke <user-id> --client <id> --role <role>`
- `access review --client <id>`
- `access review --user <id>`

Separate organization membership, client assignment and authorization.

Prevent self-elevation.

Show grant source, expiry and effective permissions.

Revocation must respect session/cache invalidation.

Bulk review identifies stale, orphaned and excessive access.

## 4.6 Staff assignment — `accounting assignment`

Commands:

- `assignment list [--client ID] [--accountant ID]`
- `assignment create --client ID --accountant ID [--reviewer ID]`
- `assignment transfer --client ID --from USER --to USER`
- `assignment workload [--user ID]`
- `assignment overdue [--as-of DATE]`
- `assignment inspect <assignment-id>`

Validate active/eligible users and client access.

Enforce separation of duties if required.

Transfer preserves history.

Workload metrics must disclose their calculation and must not invent a simplistic score.

No heuristic auto-reassignment without approval.

## 4.7 Period — `accounting period`

Commands:

- `period list --client ID [--fiscal-year YEAR]`
- `period show <period-id>`
- `period open --client ID --period PERIOD`
- `period close --client ID --period PERIOD`
- `period lock --client ID --period PERIOD`
- `period status --client ID [--period PERIOD]`

Use the actual domain state machine.

Validate fiscal boundaries, sequence and dependencies.

Close/lock invokes canonical readiness checks.

Reopen is a separate highly controlled workflow.

State transitions must be transactional and concurrency-safe.

No hidden posting/reversal side effects.

## 4.8 Closing — `accounting closing`

Commands:

- `closing status --client ID --period PERIOD`
- `closing checklist --client ID --period PERIOD`
- `closing validate --client ID --period PERIOD`
- `closing report --client ID --period PERIOD`

Checks, where supported:

- Unposted/unapproved vouchers.
- Unbalanced journals.
- Cash/bank reconciliation.
- Accounts receivable/payable.
- Inventory.
- Fixed assets.
- Tax tasks.
- Adjustments.
- Missing evidence.
- Trial balance/subledger-to-GL reconciliation.
- Sign-offs.

Each finding includes rule/version, severity, evidence and remediation.

Automated checks are not professional accounting judgment.

## 4.9 Import — `accounting import`

Commands:

- `import inspect --client ID --file PATH`
- `import validate --client ID --file PATH [--mapping PATH]`
- `import preview --job JOB_ID`
- `import execute --job JOB_ID`
- `import status <job-id>`
- `import rollback <job-id>`

Rollback is available only for proven reversible imports.

Candidate types:

- Chart of accounts.
- Opening balances.
- Customers/suppliers.
- Items/inventory.
- Fixed assets.
- AR/AP.
- GL history.
- Vouchers.
- Source documents.

Mandatory flow:

1. Inspect file.
2. Validate schema/mapping.
3. Validate business rules/references.
4. Preview normalized rows, totals and rejects.
5. Obtain approval.
6. Execute as durable job.
7. Reconcile source/accepted/rejected counts and monetary control totals.

Protect against oversized files, path traversal, symlinks, malformed archives, formula injection, malicious content and duplicate submissions.

Use bounded streaming/batches.

Do not log raw records.

A timeout returns a job ID. Query status before retry.

Never promise rollback unless all effects are reversible.

## 4.10 Migration — `accounting migration`

Commands:

- `migration status`
- `migration plan`
- `migration validate`
- `migration execute`
- `migration reconcile`
- `migration report`

Migration is a controlled project, not just import.

Capture:

- Source system/version.
- Extraction time.
- Mapping/transformation versions.
- Run identity.
- Provenance.

Reconcile counts, debit/credit totals, balances and subledgers.

Do not overwrite live data by default.

Define freeze/cutover, recovery and sign-off before production execution.

## 4.11 Documents — `accounting document`

Commands:

- `document list`
- `document inspect <id>`
- `document missing`
- `document expired`
- `document reconcile`
- `document archive <id>`

Archive only if supported by retention policy.

Distinguish business documents, vouchers and attachments.

Missing checks use versioned requirements.

Expiry uses explicit timezone/as-of date.

Preserve access control, retention and legal hold.

Never leak download URLs/content.

Archive is not delete.

Reconcile unmatched, duplicate, missing and inconsistent references.

## 4.12 Service delivery — `accounting service`

Commands:

- `service list`
- `service show <id>`
- `service status`
- `service deadline`
- `service overdue`
- `service report`

Separate:

- Contract deliverables.
- Internal target dates.
- Statutory deadlines.

Do not hardcode statutory deadlines.

Identify client-input blockers separately from internal delay.

Reports show as-of time and scope.

## 4.13 SLA — `accounting sla`

Commands:

- `sla status`
- `sla report --from DATE --to DATE`
- `sla breaches`

Define:

- Clock start/stop.
- Calendar.
- Timezone.
- Pause reasons.
- Grace periods.

Separate elapsed time from business time.

Client-caused pause requires an auditable state transition.

Percentages disclose numerator, denominator and reporting window.

## 4.14 Audit — `accounting audit`

Commands:

- `audit logs`
- `audit user <id>`
- `audit client <id>`
- `audit changes <type> <id>`
- `audit export`

Query tamper-evident records through approved services.

Filter by time, actor, action, resource, result and request ID.

Enforce scope and redaction.

Export requires explicit permission and creates an audit event.

## 4.15 Compliance — `accounting compliance`

Commands:

- `compliance check`
- `compliance rules list`
- `compliance rules show <id>`
- `compliance report`

Use versioned/effective-dated rules with provenance.

Distinguish technical validation from legal advice.

Findings include severity, rule version, evidence and remediation.

Qualified review is required before regulatory rules change.

Never claim legal compliance solely because automated checks pass.

## 4.16 System — `accounting system`

Commands:

- `system health`
- `system diagnose [--component NAME]`
- `system info`

Distinguish liveness, readiness and dependency health.

Check only actual dependencies such as DB, identity, queue and storage.

Bound timeouts and avoid diagnostic storms.

Redact infrastructure secrets and restrict topology details.

## 4.17 Database — `accounting db`

Commands:

- `db status`
- `db migrate status`
- `db migrate plan`
- `db migrate apply`
- `db backup`
- `db backup verify`
- `db restore`
- `db integrity`
- `db reconcile`

Discover the actual database and migration framework. Never assume a vendor.

Production migration requires a reviewed compatibility/recovery plan and approval.

Backup defines consistency, encryption, destination, retention and verification.

Successful backup is not proof of recoverability. Restore-test in isolation.

Restore requires:

- Target confirmation.
- Approval.
- Pre-restore recovery point where feasible.
- Maintenance control.
- Post-restore integrity and reconciliation.

Integrity checks are read-only unless a separate repair workflow is approved.

## 4.18 Cache — `accounting cache`

Commands:

- `cache status`
- `cache clear [--scope SCOPE]`

Implement only if cache exists.

Prefer scoped invalidation.

Explain impact and possible load spike.

Production-wide clear requires approval.

Do not use cache clear to hide stale-data defects.

## 4.19 Queue — `accounting queue`

Commands:

- `queue status`
- `queue inspect [--status STATUS]`
- `queue retry <job-id>`
- `queue cancel <job-id>`
- `queue dead-letter list`
- `queue dead-letter inspect <id>`

Discover actual queue/job model.

Retry only idempotent/retry-safe jobs.

Show attempts, safe error category, timestamps and correlation ID.

Redact payloads.

Prevent retry storms.

Cancellation reports whether work stopped or side effects already committed.

## 4.20 Scheduler — `accounting scheduler`

Commands:

- `scheduler status`
- `scheduler jobs`
- `scheduler inspect <name>`
- `scheduler run <name>`
- `scheduler pause <name>`
- `scheduler resume <name>`

Implement only where supported.

Discover leader/cluster semantics.

Prevent duplicate execution.

Respect locks, windows and idempotency.

Manual run shows scope/side effects and records actor, trigger source and run ID.

No arbitrary code execution through job parameters.

## 4.21 Logs — `accounting logs`

Commands:

- `logs tail`
- `logs search`

Use structured logs and correlation IDs.

Redact secrets, tokens, personal data and financial payloads.

Enforce role/environment restrictions, bounded ranges and output size.

Never read arbitrary filesystem paths.

Distinguish logs from audit evidence.

## 4.22 Storage — `accounting storage`

Commands:

- `storage inspect`
- `storage usage [--client ID]`
- `storage verify [--client ID]`
- `storage lifecycle status`

Discover provider.

Enforce tenant boundaries.

Verify references/checksums/missing blobs where supported.

Never expose credentials or unrestricted URLs.

Retention/legal hold overrides cleanup convenience.

## 4.23 Security — `accounting security`

Commands:

- `security inspect`
- `security scan`
- `security access-review`
- `security sessions`
- `security revoke-session`

Implement only where supported.

Use established scanners and controls; do not invent a security score.

Inspect configuration, dependency advisories, authentication posture and access.

No destructive production penetration tests.

Restrict sensitive findings.

## 4.24 Config — `accounting config`

Commands:

- `config validate`
- `config show`
- `config diff`
- `config reload`

`config show` must redact secrets.

Validate schema, required values, cross-field constraints and secret references.

Show effective environment.

No implicit production mutation.

Reload must be atomic or fail safely.

## 4.25 Version — `accounting version`

Print:

- CLI version.
- Safe build revision.
- API compatibility version, if applicable.
- Server version only when authenticated and safe.

Do not expose hostnames, secrets or sensitive deployment metadata.

---

# 5. Developer Workflow Specification

Prefer existing Cargo tasks, scripts, Makefile/justfile and CI.

Candidate capabilities:

| Capability | Candidate | Safety |
|---|---|---|
| Setup | `dev setup` | Document/check prerequisites |
| Doctor | `dev doctor` | Read-only toolchain/environment checks |
| Run | `dev run` | Local target only |
| Tests | `dev test`, `dev test unit/integration/e2e` | Use existing suites |
| DB reset | `dev db reset` | Development/test only, hard production guard |
| Seed | `dev db seed` | Deterministic synthetic data |
| Migration | `dev db migrate` | Existing migration framework |
| Lint/format/check/build | `dev lint/format/check/build` | Repository conventions |
| API types | `dev api generate` | Reproducible generated output |
| PWA inspect | `dev pwa inspect` | Only if frontend actually uses PWA |

Do not create wrappers that merely duplicate standard commands.

Database reset must reject production-like environments.

Seed data must be synthetic and deterministic.

Generated files must be reproducible and diff-checked.

Use targeted tests during development and full CI gates at appropriate milestones.

---

# 6. Architecture Requirements

## 6.1 Thin adapter architecture

```text
Terminal / CI
  -> CLI adapter
       - Parse arguments
       - Validate input
       - Confirm consequential actions
       - Render output
       - Map exit codes
  -> Application use cases / API client
       - Auth context
       - Client scope
       - Policy
       - Validation
       - Idempotency
       - Transactions
       - Audit
       - Orchestration
  -> Domain rules and ports
  -> Infrastructure adapters
       - DB
       - Identity
       - Queue
       - Storage
```

The CLI must not implement accounting calculations, directly update business tables, bypass transaction/audit/idempotency or make authorization decisions from local role-name checks alone.

## 6.2 Choose execution model from evidence

Compare:

1. Authenticated API client.
2. In-process application services/server-side admin binary.
3. Approved hybrid.

Criteria:

- Deployment topology.
- Existing API coverage.
- Identity model.
- Tenant isolation.
- DB ownership.
- Audit consistency.
- Operator installation.
- Operational risk.

**Default recommendation:** For a deployed web app and operator workstations, use an authenticated server API.

A server-side binary using shared application services may fit controlled server operations.

Never give operator workstations direct production DB access as a shortcut.

## 6.3 Rust-specific rules

- Follow repository edition, MSRV, async runtime, error and dependency conventions.
- Typed errors at domain/application boundaries; convert to CLI-safe errors at outer boundary.
- Avoid `unwrap()`/`expect()` on external input or fallible I/O.
- Respect cancellation/timeouts.
- Do not hold locks across `.await`.
- Use established structured logging (`tracing` if already used); redact secrets.
- Validate paths, symlinks, file sizes and archive expansion limits.
- Do not implement custom cryptography.
- Evaluate any new crate for maintenance, license, MSRV, security advisories, feature footprint and existing alternatives.
- Do not add a second async runtime or a large framework without a documented need.

For each dependency proposal record:

- Purpose.
- Alternatives.
- Maintenance status.
- License.
- MSRV.
- Security.
- Whether an equivalent already exists.

## 6.4 Long-running operations

Persist:

- Durable job/operation ID.
- Status.
- Progress/checkpoints.
- Result.

Provide status/inspect and safe retry.

Cancellation only if semantics are reliable.

Use bounded batches, idempotency and reconciliation.

A terminal session must not be the only record of a production operation.

---

# 7. TDD, Security and Quality

## 7.1 Test pyramid

1. **Unit:** Parsing, validation, output, exit mapping, risk policy, redaction, config precedence.
2. **Application:** Use-case behavior, authorization, tenant isolation, lifecycle, audit, idempotency, concurrency.
3. **Integration:** Real test DB using repository harness, migrations, transactions, auth/queue/storage adapters.
4. **Black-box CLI:** Execute binary; verify stdout/stderr/exit codes, JSON schema, prompts, non-interactive mode and secret redaction.
5. **E2E:** Client onboarding, user/access provisioning, assignment transfer, import/reconcile, period readiness, audit and recovery.
6. **Property/fuzz where valuable:** Parsers, import boundaries, pagination, serialization and path validation.

## 7.2 Mandatory security tests

- Client A user cannot inspect/mutate client B.
- User cannot self-elevate.
- Disabled user cannot execute commands.
- Revoked access takes effect as designed.
- Unauthorized operations fail closed.
- `--yes` cannot bypass R4 approval.
- Dry-run makes no business mutation.
- stdout/stderr/JSON/logs redact secrets.
- Traversal/oversized/malformed files are rejected.
- Repeated idempotency key cannot duplicate effects.
- Concurrent period transitions cannot corrupt state.
- Restore/migration enforce environment and approval.

## 7.3 Accounting integrity tests

Where modules exist:

- Debit/credit invariants.
- Posted voucher immutability.
- Period lock behavior.
- Import totals.
- Opening balance/subledger reconciliation.
- Migration provenance.
- Approved reversal workflows.

## 7.4 TDD loop for every vertical slice

1. Select one small outcome and contract.
2. Inspect existing use case/domain behavior.
3. Write acceptance and negative cases.
4. Add failing tests.
5. Implement minimal behavior through existing service/API.
6. Add scope, authorization, audit, idempotency and concurrency tests.
7. Add CLI output/exit behavior.
8. Run targeted tests.
9. Run relevant integration/security/accounting tests.
10. Run fmt, clippy/check and approved broader tests.
11. Inspect Git diff for unrelated changes.
12. Independent review against spec.
13. Update docs and coverage matrix.
14. Stop at approval gate.

## 7.5 Definition of Done

A command is complete only when the following are verified:

- Help.
- Arguments.
- Validation.
- Service delegation.
- Authorization.
- Client scope.
- Risk controls.
- Dry-run where relevant.
- Audit/idempotency/concurrency.
- Stable text/JSON.
- Exit codes.
- Safe errors.
- Tests.
- Accounting invariants.
- Observability.
- Documentation.

---

# 8. Operational Readiness

## 8.1 Observability

Use structured logs, request/correlation ID, operation ID, duration, outcome, error category, environment and opaque client ID.

Avoid secrets, document bodies, financial payloads and high-cardinality metric labels.

## 8.2 Reliability

- Bound timeouts.
- Retry only transient retry-safe operations.
- Use backoff/jitter where appropriate.
- Respect cancellation.
- Handle partial failures.
- Stream large files.
- Bound memory/concurrency.
- Use checksums/manifests.
- Define timezone semantics.

## 8.3 Backup and Disaster Recovery

Document:

- Consistency model.
- Encryption.
- Retention.
- Access.
- Verification.
- Isolated restore-test cadence.
- Approved RPO/RTO.
- Recovery owner.
- Approval.
- Post-restore reconciliation.

Never invent RPO/RTO.

## 8.4 Privacy

- Minimize displayed/exported data.
- Mask identifiers in broad lists where appropriate.
- Require export permission.
- Apply retention/legal hold.
- Treat logs, exports, temporary files and shell history as data-leak surfaces.

## 8.5 Operator UX

- Consistent verbs/nouns.
- Contextual help.
- Vietnamese UTF-8 support.
- Explicit dates/timezones.
- Clear permission/scope errors.
- Dry-run for consequential operations.
- No color-only statuses.
- Copyable request/error IDs.

---

# 9. Phased Roadmap and Approval Gates

| Phase | Scope | Gate |
|---|---|---|
| 0 Discovery | Read-only repository and capability mapping | Product/technical approval |
| 1 Foundation | CLI packaging decision, help/version, config, auth, scope, output, exit codes, black-box tests | Architecture review |
| 2 Read-only business | Client/user/access/assignment/period/audit reads | Scope/security review |
| 3 Mutations | Client/user/access/assignment/period transitions | Per-command approval |
| 4 Accounting operations | Closing, import, migration, documents, service, SLA, compliance | Accounting integrity review |
| 5 System operations | DB, backup/restore, queue, scheduler, storage, security | Operations/DR review |
| 6 Developer/automation | Consolidate dev tasks, CI output, completions, scheduled reports | CI/release review |

## Provisional priority

**P0**

- Help/version.
- Config validate.
- System health.
- Client list/show.
- Access inspect.
- Audit logs.

**P1**

- User/role/access.
- Assignment.
- Period status.
- Closing checklist.

**P2**

- Import.
- Documents.
- Service.
- SLA.
- Reconciliation.

**P3**

- Migration.
- Backup/restore.
- Queue retry.
- Scheduler.
- Compliance automation.

**P4**

- Advanced bulk automation.
- Cross-client analytics.

## Required product-owner decisions

Do not invent answers:

1. Single provider organization or multi-organization SaaS?
2. CLI on operator machines, application server or both?
3. Is there an authenticated admin API?
4. Existing identity provider and machine-auth method?
5. Authoritative organization/tenant/client hierarchy?
6. Cross-client visibility rules for Operations Managers?
7. Which actions require maker-checker/dual control?
8. Which actions require ticket/change reference?
9. Approved RPO/RTO and backup retention?
10. Import formats and legacy systems in scope?
11. Who owns and approves accounting/regulatory rules?
12. Which exports may contain personal/tax identifiers?
13. Audit retention/export policy?
14. Which operations may be scheduled?
15. CLI distribution, signing and update mechanism?

## Documentation deliverables

After approval, create/update only useful, non-empty docs following repository conventions:

```text
docs/cli/
├── README.md
├── architecture.md
├── command-catalog.md
├── permissions.md
├── safety-model.md
├── output-contract.md
├── operations-runbook.md
├── backup-restore.md
├── testing.md
└── decisions/
```

Command coverage matrix columns:

`Command | Current status | Existing use case/API | Permission | Client scope | Risk | Tests | Decision | Evidence`

---

# 10. Agent-Neutral Implementation Prompts

Use in order. Do not skip approval gates.

Save this document at repository root as:

`ACCOUNTING_RUST_CLI_SPEC_AND_IMPLEMENTATION_PROMPTS.md`

## Prompt 0 — Master Operating Instructions

```text
Act as a Principal Rust Software Engineer for a production multi-client accounting platform.

Read ACCOUNTING_RUST_CLI_SPEC_AND_IMPLEMENTATION_PROMPTS.md completely.

Preserve project identity `accounting`, current working directory and all user changes.

Treat current directory as repository root; do not search the whole machine.

Read AGENTS.md and all repository instructions.

Use actual architecture, database, auth, tenant model and test conventions; do not assume.

Discovery before implementation. Evidence before assumptions.

TDD every behavior. Reuse application services. No direct DB business writes.

No destructive operation, production migration, data reset, deployment, dependency/schema change without approval.

Work in small vertical slices; test, inspect diff and report evidence.

Follow phases and STOP at every approval gate.
```

## Prompt 1 — Phase 0 Discovery (READ-ONLY)

```text
Execute Phase 0 only.

Strictly read-only:
- No files changed.
- No dependencies added.
- No config/schema edits.
- No migrations.
- No seeds.
- No resets.
- No source changes.

Confirm current repository root and Git status. Read repository instructions.

Map:
- Workspace/crates/binaries/features/MSRV/dependencies and build/test commands.
- Domain/application services, API coverage and candidate command capabilities.
- Database/migrations/transactions.
- Auth/identity, roles/membership, tenant/client isolation.
- Audit/logging, config, queues, scheduler, storage and deployment.
- Existing tests and CI.

Run safe existing baseline checks; record exact command, exit code and duration.

Fill command matrix with:
EXISTS / PARTIAL / MISSING / CONFLICT / NOT APPLICABLE
and evidence.

Compare API client vs in-process vs hybrid; assess dependencies only against existing patterns.

Deliver:
1. Executive summary.
2. Repository map.
3. Architecture/data flow.
4. Access model.
5. Command matrix.
6. Test baseline.
7. Risks and unknowns.
8. Alternatives.
9. Recommended first slice.
10. Approval questions.

Separate facts from assumptions. Cite paths, symbols, tests and command output.

STOP. Do not implement.
```

## Prompt 2 — Architecture and Contracts (NO CODE)

```text
Use the approved discovery report.

Decide CLI packaging and execution model from evidence.

Specify every approved command:
- Arguments.
- Outputs.
- Permission.
- Tenant/client scope.
- Risk.
- Validation.
- Side effects.
- Audit.
- Idempotency.
- Concurrency.
- Retry.
- Tests.

Define:
- Auth/config.
- Output JSON schema.
- Exit codes.
- Long-running job lifecycle.
- Test harness.

Compare alternatives and select the simplest safe design.

Record ADRs.

Do not add dependencies or code.

Deliver architecture report, command catalog, permission/risk matrix, contracts, TDD plan, phased slices and unresolved questions.

STOP for approval.
```

## Prompt 3 — CLI Foundation

```text
Implement only approved foundation scope.

Inspect current diff and patterns first.

TDD:
- Help/version.
- Parsing.
- Config validation/redaction.
- Output modes.
- Exit mapping.
- Non-interactive behavior as applicable.

Use existing dependencies unless an approved ADR says otherwise.

Keep CLI thin.

Add black-box tests.

Prove JSON validity and secret redaction.

Run targeted tests, fmt, clippy/check and approved wider checks.

Inspect full diff.

Do not implement business commands yet.

Report exact files/tests/results/risks and STOP for review.
```

## Prompt 4 — Read-only Business Vertical Slice

```text
Implement only approved read-only commands:
- Client list/show.
- User list/show.
- Access inspect.
- Assignment list/workload.
- Period status.
- Audit query, if approved.

Verify existing use case/API and server-side scope enforcement.

TDD:
- Positive and negative cross-client authorization tests.
- Pagination/filter validation.
- Redaction.
- Stable text/JSON.
- Exit codes.

No mutation and no direct DB handler.

If service cannot guarantee scope, STOP and report the missing capability.

Test, inspect diff, update coverage matrix and docs.

STOP for review.
```

## Prompt 5 — Identity, Role and Access Mutations

```text
Inspect identity provider, role/membership model, session invalidation and audit.

TDD:
- Grant/revoke.
- Unauthorized action.
- Self-elevation denial.
- Last-admin protection.
- Disabled user.
- Client isolation.
- Concurrency.
- Audit.
- Revocation behavior.

Use existing invitation/reset workflows.

Never print or accept plaintext passwords/reset tokens.

No direct identity-table writes.

`--yes` cannot bypass high-risk approval.

Implement only approved scope, test and STOP for review.
```

## Prompt 6 — Client Lifecycle and Assignment

```text
Inspect lifecycle invariants, service/contract model, eligibility, assignment history and separation of duties.

TDD:
- Invalid profile.
- Duplicate identity policy.
- Activation prerequisites.
- Suspension impact.
- Archival retention.
- Inactive accountant.
- Reviewer/preparer constraints.
- Transfer history.
- Concurrency.
- Dry-run.
- Audit.

No physical deletion; no invented legal rules or workload score.

If domain capabilities are missing, propose the smallest application-layer change and STOP for approval.
```

## Prompt 7 — Period and Closing

```text
Inspect actual period state machine, posting rules, GL/subledger invariants and canonical closing checklist.

TDD:
- Valid/invalid transitions.
- Fiscal boundaries.
- Unposted vouchers.
- Reconciliation blockers.
- Missing evidence.
- Sign-offs.
- Lock behavior.
- Concurrent transitions.
- Client isolation.

Use canonical application services.

No duplicated accounting calculation or hidden posting/reversal.

Findings include rule/version, severity, evidence and remediation.

Implement approved read/validate scope first.

STOP before reopen or production lock without separate approval.
```

## Prompt 8 — Import and Migration

```text
Implement stages:

inspect -> validate -> preview -> execute -> status -> reconcile

Do not start with execute.

Inspect mapping, validation, job, storage, transaction, malware scanning and audit capabilities.

TDD:
- Malformed/oversized files.
- Traversal/symlinks.
- Invalid mapping.
- Duplicates/idempotency.
- Dry-run.
- Partial failure.
- Timeout/status.
- Retry.
- Source provenance.
- Rejected rows.
- Monetary/debit-credit reconciliation.
- Tenant isolation.

Use bounded streaming/batches and durable job IDs.

Never promise rollback unless proven.

Use synthetic isolated fixtures only.

No production import/cutover.

STOP before enabling consequential execution.
```

## Prompt 9 — Documents, Service, SLA and Compliance

```text
Inspect document metadata/retention/legal hold, engagement, deadline/calendar/timezone and versioned rule model.

TDD:
- Missing/expired.
- Duplicates/unmatched.
- Timezone.
- Client-caused waiting.
- Business-time SLA.
- Denominator/window.
- Rule effective dates.
- Scope.
- Export audit.
- Redaction.

Do not hardcode statutory deadlines or uncertain legal interpretation.

Automated checks do not constitute legal advice or professional sign-off.

Report missing rule sources for qualified review.
```

## Prompt 10 — System Operations and DR

```text
Discover actual deployment topology and infrastructure.

Start read-only health/status.

Implement backup verification, queue, scheduler, storage and security only in approved slices.

No production restore/migration during development.

No arbitrary SQL/filesystem deletion.

Retry only idempotent jobs.

Prevent duplicate scheduler runs.

Use scoped cache invalidation.

Redact secrets.

Restore must be isolated-tested and followed by integrity/reconciliation.

Obtain approved RPO/RTO; never invent values.

TDD:
- Dependency failure.
- Timeout.
- Partial result.
- Wrong environment.
- Missing approval.
- Concurrency.
- Retry ambiguity.

Produce tested runbooks.

STOP for operations sign-off.
```

## Prompt 11 — Developer Workflow and CI

```text
Inspect Cargo tasks, scripts, Makefile/justfile, CI, frontend tooling and DB test harness.

Consolidate instead of duplicate.

Add wrappers only when they materially improve safety/usability.

TDD:
- Setup/doctor.
- Targeted/full tests.
- Lint/format/check/build.
- Deterministic synthetic seed.
- Safe dev/test DB reset.
- Reproducible codegen.

Hard-block DB reset outside dev/test.

Verify wrappers invoke expected underlying tasks.

Document exact behavior.
```

## Prompt 12 — Independent Review (NO FIXES)

```text
Act as independent principal-level reviewer.

Do not modify code.

Review specification, ADRs and implementation for:

- Undocumented commands.
- Privilege escalation.
- Client isolation.
- Auth/session.
- Direct DB access.
- Duplicated rules.
- Dangerous defaults.
- Confirmation bypass.
- Dry-run.
- Idempotency/retry/concurrency.
- Audit.
- Secret/PII leakage.
- Import/migration integrity.
- Accounting invariants.
- DR.
- Performance.
- Dependencies.
- MSRV/license.
- Test/documentation gaps.

Classify Critical/High/Medium/Low with evidence and impact.

Identify features to disable pending remediation.

Passing tests alone is not approval.

Deliver findings and STOP.
```

## Prompt 13 — Remediation and Release Readiness

```text
Fix only explicitly approved review findings.

Add regression test first for each.

Run targeted and relevant integration/security/accounting tests.

Inspect diff.

Update docs and coverage.

Final reconcile every command against:
- Contract.
- Permissions.
- Scope.
- Audit.
- Idempotency.
- Concurrency.
- Approval.
- JSON.
- Exit codes.
- Runbooks.
- CI.

Report exact commands/results, known limitations, recovery plan and residual risks.

Do not deploy or touch production data.

Request explicit release approval.
```

## Prompt 14 — Future Command Proposal Protocol

```text
For every new command:

1. State operator problem.
2. Verify capability does not already exist.
3. Justify CLI as interface.
4. Define actor/permission/scope/environment.
5. Define arguments/validation/output/exit code.
6. Define risk/side effects.
7. Define dry-run/approval/audit/idempotency/concurrency.
8. Define tests.
9. Compare alternatives.
10. Update catalog.
11. Request approval.

Reject commands that create a DB backdoor, duplicate business rules, expose secrets or bypass existing controls.
```

---

# 11. Final Recommendation

Do not implement the full command catalog in one pass.

First prove the repository architecture and security boundaries.

Then ship a small, read-only, client-scoped vertical slice with black-box tests.

Only after that contract is proven should the team add mutations, imports, period transitions and infrastructure operations.

The best CLI is not the one with the most commands or abstractions.

It is the smallest coherent interface that reuses authoritative application use cases, enforces client isolation, produces trustworthy audit evidence and remains safe under failure.