# Research: CLI Commands for User Management

## Decisions

1. **CLI Argument & Hidden Password Crates (`clap = "4"`, `rpassword = "7"`):**
   - **Decision:** Add `clap = { version = "4", features = ["derive"] }` and `rpassword = "7"` to `Cargo.toml`.
   - **Rationale:** `clap` derive provides typed subcommands (`create-user`, `list-users`, `set-role`, `enable-user`, `disable-user`, `reset-password`, `revoke-sessions`), help text, and validation. `rpassword` reads hidden TTY input without echoing secrets to terminal or shell history.
   - **Password Input Precedence:**
     1. `--password-stdin` (reads trimmed line from `stdin`)
     2. `ACCOUNTING_CLI_PASSWORD` environment variable
     3. Interactive hidden TTY prompt via `rpassword::prompt_password` (with confirmation prompt on `create-user` and `reset-password`).
     No `--password <plaintext>` CLI flag is provided so secrets never appear in `ps` / shell history.

2. **Core Logic Separation (`src/firm/user_cli.rs` + `src/bin/user_admin.rs`):**
   - **Decision:** Place all transactional DB operations and validation in `src/firm/user_cli.rs` (returning `Result<..., ApiError>`), and keep `src/bin/user_admin.rs` as a thin CLI runner.
   - **Rationale:** Allows `cargo test` unit tests on CLI parsing & validation without requiring live PostgreSQL, and keeps `src/bin/user_admin.rs` small and testable.

3. **Transactional Last-Admin Guard & Session Revocation:**
   - **Decision:** Inside `BEGIN..COMMIT`, lock target user row (`FOR UPDATE`) and, if demoting or disabling an active `ADMIN`, lock all active `ADMIN` rows (`SELECT id FROM provider_users WHERE role = 'ADMIN' AND is_active = TRUE FOR UPDATE`) before rejecting if `len() <= 1`. On `disable-user`, `set-role`, and `reset-password`, execute `DELETE FROM provider_sessions WHERE user_id = $1` in the same transaction.
   - **Rationale:** Prevents concurrent demotion races and guarantees revoked credentials/roles take effect immediately.

4. **Database Schema Impact:**
   - **Decision:** Zero new SQL migrations needed; operates on existing `provider_users`, `provider_sessions`, and `operational_audit_logs` (`migrations/control/0001..0003`).
