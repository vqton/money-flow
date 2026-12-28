# Feature Specification: CLI Commands for User Management

**Feature Branch**: `007-cli-user-management`

**Created**: 2026-12-28

**Status**: Draft

**Input**: User description: "implement CLI cmds for user management"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Bootstrap & Create Provider Users via CLI (Priority: P1)

As an on-premises system operator, I want a CLI command to create provider user accounts (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`) directly against the Firm Control Plane so I can bootstrap the initial `ADMIN` on a fresh production server or provision staff accounts without needing an existing logged-in web session.

**Why this priority**: A fresh production deployment starts with zero users; operators cannot log into the web UI or call `POST /api/v1/firm/users` without first bootstrapping an `ADMIN` via CLI.

**Independent Test**: Running the create-user CLI command against an initialized Control Plane database creates the user with Argon2id-hashed credentials, assigns the requested role, records an operational audit entry, and enables immediate login via `/api/v1/auth/login`.

**Acceptance Scenarios**:

1. **Given** a fresh Control Plane database with zero `ADMIN` users, **When** the operator runs the create-user command with username, full name, role `ADMIN`, and password via secure input (interactive prompt or stdin), **Then** the user is created as active `ADMIN` and logged in `operational_audit_logs`.
2. **Given** an existing username `admin`, **When** the operator runs create-user with `ADMIN` or `admin` (case-insensitive), **Then** the command exits non-zero with a clear duplicate-username error and leaves existing data untouched.
3. **Given** a password shorter than 8 characters or an invalid role, **When** create-user is executed, **Then** the command rejects it with a clear validation error and exits non-zero.

---

### User Story 2 - List, Change Role, and Enable/Disable Users via CLI (Priority: P1)

As an on-premises administrator, I want CLI commands to list provider users, update a user's role, and enable or disable accounts so I can audit staff access and lock compromised accounts even if the web UI is unavailable.

**Why this priority**: Essential operational control for on-prem accounting firms and incident response.

**Independent Test**: Running list-users outputs all users without password hashes; running disable-user or set-role updates the user, revokes active sessions for disabled/demoted users, and blocks demoting or disabling the last active `ADMIN`.

**Acceptance Scenarios**:

1. **Given** multiple provider users in the Control Plane, **When** the operator runs list-users (table or JSON output), **Then** the command displays `id`, `username`, `full_name`, `role`, `is_active`, and `created_at` — never `password_hash`.
2. **Given** an active user with active sessions, **When** the operator runs disable-user or changes their role via set-role, **Then** the user record is updated, their active sessions are revoked immediately, and an audit entry is written.
3. **Given** only one active `ADMIN` remains, **When** the operator attempts to disable that user or demote them to `CHIEF_ACCOUNTANT`/`ACCOUNTANT`, **Then** the command refuses with an error and exits non-zero.

---

### User Story 3 - Emergency Password Reset & Session Revocation via CLI (Priority: P2)

As an on-premises operator, I want CLI commands to reset a locked-out user's password and revoke all active sessions for a user so admins can recover access or force immediate sign-out across all browsers.

**Why this priority**: Critical recovery path when an `ADMIN` forgets their password or a staff device is lost.

**Independent Test**: Running reset-password updates the Argon2id hash, revokes existing sessions for that user, logs the action, and allows login only with the new password.

**Acceptance Scenarios**:

1. **Given** an existing user, **When** the operator runs reset-password with a new valid password via secure input, **Then** the password hash is updated, all existing sessions for that user are deleted, and `CLI_RESET_PASSWORD` is recorded in `operational_audit_logs`.
2. **Given** an existing user with active sessions, **When** the operator runs revoke-sessions, **Then** all active sessions for that user are deleted and subsequent API requests with old cookies return `401 Unauthorized`.

---

### Edge Cases

- **Password Exposure Prevention**: CLI MUST accept passwords via interactive hidden prompt, stdin (`--password-stdin`), or environment variable — never logging or echoing plaintext passwords to stdout, logs, or `operational_audit_logs`.
- **Idempotency / Missing User**: Updating, disabling, resetting password, or revoking sessions for a non-existent username MUST fail cleanly with a clear not-found error and non-zero exit code.
- **Last-Active-Admin Concurrency**: Role-change and disable operations MUST lock active `ADMIN` rows inside the database transaction before checking the remaining-admin count.
- **Unreachable Database**: If the Control Plane database is unreachable, the CLI MUST exit non-zero with a clear connection error without panicking.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: System MUST provide a unified CLI subcommand suite for user management: `create-user`, `list-users`, `set-role`, `enable-user`, `disable-user`, `reset-password`, and `revoke-sessions`.
- **FR-002**: System MUST support machine-readable (`--json`) and human-readable table output on `list-users`, strictly omitting `password_hash`.
- **FR-003**: System MUST enforce the fixed 3-role RBAC model (`ADMIN`, `CHIEF_ACCOUNTANT`, `ACCOUNTANT`) and minimum password length (`>= 8` characters) using Argon2id hashing.
- **FR-004**: System MUST enforce the last-active-`ADMIN` protection inside a transactional lock on `set-role` and `disable-user`.
- **FR-005**: System MUST immediately revoke active sessions (`provider_sessions`) when a user is disabled, demoted, or has their password reset.
- **FR-006**: System MUST record every mutating CLI user-management action in `operational_audit_logs` (`actor_user_id = NULL`, `details` containing target username/role/source `"CLI"`).

### Key Entities

- **ProviderUser**: Existing `provider_users` entity (`id`, `username`, `password_hash`, `full_name`, `role`, `is_active`, `created_at`).
- **ProviderSession**: Existing `provider_sessions` entity invalidated on disable, role change, password reset, or explicit revocation.
- **OperationalAuditLog**: Existing `operational_audit_logs` entity recording CLI administrative actions.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An operator can bootstrap a fresh Control Plane database with an `ADMIN` user in a single CLI command and log into the web UI immediately.
- **SC-002**: Disabling or resetting a user's password via CLI invalidates 100% of their active browser sessions immediately.
- **SC-003**: Attempting to disable or demote the last active `ADMIN` fails 100% of the time with zero partial state changes.
- **SC-004**: Zero plaintext passwords appear in CLI output, logs, or `operational_audit_logs`.

## Assumptions

- The CLI connects to `CONTROL_DATABASE_URL` (same configuration source as the server) and runs Control Plane migrations if needed before executing commands.
- Existing dev-only `src/bin/seed_dev_users.rs` can either be superseded by or kept separate from the production user-management CLI binary.
