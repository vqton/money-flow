# Phase 0 — Admin & Operations Discovery (`money-flow`)

## 1. Current Architecture (VERIFIED)
- **Backend (`Cargo.toml`)**: Rust 2024 (`domain`, `app`, `store-sqlite`, `sync`, `api`, `server`, `tools`).
- **Databases**: `registry.db` (users, sessions, companies, user-company role assignments, registry audit logs) + `{MST}.db` per client company.
- **Auth & RBAC**: `RegistryAuthBackend` (`apps/server/src/auth_store.rs`), `RequireSession`, `RequireSystemAdmin`, `Role` (`SystemAdmin`, `ChiefAccountant`, `GeneralAccountant`, `Cashier`, `StockKeeper`, `Auditor`).
- **Admin UI (`frontend/src/views/AdminView.svelte`)**: Create User, Create Company, Assign User to Company, Searchable Audit Trail (`DataGrid`), System Operations (`/health`, `/ready`, `/metrics`).
- **CLI (`apps/tools`)**: `accounting` (`system health`, `db migrate|backup|integrity-check`, `user create`, `assignment grant`, `client list`, `audit list`, `period status`) + `tools` (`seed-demo`).
