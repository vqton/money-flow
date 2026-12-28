---
description: "Actionable task list for 007-cli-user-management"
---

# Tasks: CLI Commands for User Management

**Input**: Design documents from `/specs/007-cli-user-management/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/cli-contract.md`

## Phase 1: Setup

- [ ] T001 Add `clap = { version = "4", features = ["derive"] }` and `rpassword = "7"` to `Cargo.toml`
- [ ] T002 Scaffold `src/firm/user_cli.rs` and export `pub mod user_cli;` in `src/firm/mod.rs`

## Phase 2: User Story 1 — Bootstrap & Create Provider Users (Priority: P1) 🎯 MVP

- [ ] T003 [US1] Write unit tests in `src/firm/user_cli.rs` for `normalize_username`, `validate_password_strength` (`>= 8` chars), and `resolve_password_input`
- [ ] T004 [US1] Implement `cli_create_user` (Argon2id hash, case-insensitive duplicate guard, `operational_audit_logs` `CLI_CREATE_USER`) in `src/firm/user_cli.rs`

## Phase 3: User Story 2 — List, Set Role & Enable/Disable Users (Priority: P1)

- [ ] T005 [US2] Write unit tests in `src/firm/user_cli.rs` for `CliUserRow` serialization (verifies `password_hash` absent) and role/last-admin validation helpers
- [ ] T006 [US2] Implement `cli_list_users`, `cli_set_role`, `cli_set_user_active` (transactional `FOR UPDATE` last-`ADMIN` guard, `DELETE FROM provider_sessions`, `operational_audit_logs`) in `src/firm/user_cli.rs`

## Phase 4: User Story 3 — Reset Password & Revoke Sessions (Priority: P2)

- [ ] T007 [US3] Implement `cli_reset_password` (Argon2id + session revocation + `CLI_RESET_PASSWORD`) and `cli_revoke_sessions` (`CLI_REVOKE_SESSIONS`) in `src/firm/user_cli.rs`

## Phase 5: Binary Entrypoint & Verification

- [ ] T008 Create `src/bin/user_admin.rs` with `clap` subcommands (`create-user`, `list-users`, `set-role`, `enable-user`, `disable-user`, `reset-password`, `revoke-sessions`) + `clap` parser unit tests
- [ ] T009 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` and verify `user_admin --help`
- [ ] T010 Run `/requesting-code-review`, `codegraph sync`, and commit
