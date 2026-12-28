# CLI Contract: `user_admin`

Binary: `cargo run --bin user_admin -- <SUBCOMMAND>` (or compiled `user_admin`)

## Subcommands

1. `create-user --username <USERNAME> --full-name <FULL_NAME> [--role <ADMIN|CHIEF_ACCOUNTANT|ACCOUNTANT>] [--password-stdin]`
   - Default `--role`: `ACCOUNTANT`
   - Password source: `--password-stdin` | `ACCOUNTING_CLI_PASSWORD` | hidden TTY prompt
   - Exit 0: prints created `id`, `username`, `role`
   - Exit non-zero: duplicate username, password < 8 chars, invalid role, DB error

2. `list-users [--json]`
   - Exit 0: prints table or JSON array (`id`, `username`, `full_name`, `role`, `is_active`, `created_at`)

3. `set-role --username <USERNAME> --role <ADMIN|CHIEF_ACCOUNTANT|ACCOUNTANT>`
   - Revokes active sessions for target user
   - Exit non-zero if user not found or demoting last active `ADMIN`

4. `enable-user --username <USERNAME>`
   - Sets `is_active = TRUE`

5. `disable-user --username <USERNAME>`
   - Sets `is_active = FALSE` and revokes active sessions
   - Exit non-zero if user not found or disabling last active `ADMIN`

6. `reset-password --username <USERNAME> [--password-stdin]`
   - Updates `password_hash` (Argon2id) and revokes active sessions

7. `revoke-sessions --username <USERNAME>`
   - Deletes all rows in `provider_sessions` for user and prints revoked count
