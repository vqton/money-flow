# Data Model: CLI Commands for User Management

No new database migrations required. Uses existing Firm Control Plane tables:

- `provider_users` (`id`, `username`, `password_hash`, `full_name`, `role`, `is_active`, `created_at`)
- `provider_sessions` (`token`, `user_id`, `active_company_id`, `expires_at`, `created_at`)
- `operational_audit_logs` (`actor_user_id`, `company_id`, `action`, `details`, `created_at`)

## CLI Output DTOs

### `CliUserRow` (for `list-users` & `--json`)
- `id`: `i64`
- `username`: `String`
- `full_name`: `String`
- `role`: `String` (`ADMIN` | `CHIEF_ACCOUNTANT` | `ACCOUNTANT`)
- `is_active`: `bool`
- `created_at`: `DateTime<Utc>`
*(Strictly omits `password_hash`.)*

## Operational Audit Actions
- `CLI_CREATE_USER`: `{ "target_username": "...", "role": "...", "source": "CLI" }`
- `CLI_SET_ROLE`: `{ "target_username": "...", "old_role": "...", "new_role": "...", "source": "CLI" }`
- `CLI_ENABLE_USER`: `{ "target_username": "...", "source": "CLI" }`
- `CLI_DISABLE_USER`: `{ "target_username": "...", "source": "CLI" }`
- `CLI_RESET_PASSWORD`: `{ "target_username": "...", "source": "CLI" }`
- `CLI_REVOKE_SESSIONS`: `{ "target_username": "...", "revoked_count": N, "source": "CLI" }`
