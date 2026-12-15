# Admin & Operations Capability Matrix

| # | Capability | Status | Evidence |
|---|---|---|---|
| 1 | **Organization Management** (Branches, Depts, Employees) | **MISSING** | No `departments` or `employees` master tables; only `registry.db` |
| 2 | **Client Companies** (Create, List, Status, Settings, ERC) | **EXISTS / PARTIAL** | `registry.db` (`companies`), `0014_company_erc_fields.sql`, `AdminView`, `accounting client list` |
| 3 | **Users** (Create, Password, Session, Lock/Deactivate) | **PARTIAL** | `create_user`, `login`, `logout` exist; no lock/deactivate/session-list UI |
| 4 | **Roles & Permissions** | **EXISTS** | `domain::auth::Role` + `RequireSystemAdmin` + per-route RBAC |
| 5 | **Client Assignments & Workload** | **PARTIAL** | `assign_company` + `PracticeView`; no primary/secondary/effective-date history |
| 6 | **Accounting Periods & Closing** | **EXISTS** | `app::gl::periods`, `CloseTaxEinvView`, `accounting period status` |
| 7 | **Import & Migration** | **EXISTS / PARTIAL** | `opening-balances` + `BankReconcileView` CSV; no general dry-run import hub |
| 8 | **Documents** | **EXISTS** | `crates/api/src/documents.rs` + `markitdown.rs` |
| 9 | **Services & SLA** | **MISSING** | No service catalog or SLA tracking tables |
| 10 | **Audit & Compliance** | **EXISTS** | Immutable `audit_logs` (`0003`, `0007` triggers), `AdminView`, `accounting audit list` |
| 11 | **System Operations & Observability** | **EXISTS** | `/health`, `/ready`, `/metrics`, `x-request-id`, `errorReporter.ts`, `AdminView` |
| 12 | **Database, Backup & Recovery** | **EXISTS** | `accounting db migrate|backup|integrity-check`, `VACUUM INTO` (`cli_ops.rs`) |
| 13 | **System Configuration** | **PARTIAL** | `ServerConfig::from_env` + `company_settings`; no global runtime config UI |
