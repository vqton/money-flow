# Phase 0 — Observability & Diagnostics Discovery (`money-flow`)

## 1. Current Capability Matrix

| Area | Current Implementation (Evidence) | Status |
|---|---|---|
| **Logging** | `tracing` + `tracing-subscriber` (`EnvFilter`) in `apps/server/src/main.rs:16-17` & `apps/tools/src/main.rs:11-12` | **Partial** (no JSON prod format, no request_id/trace_id fields, no file rotation) |
| **Error handling** | `ApiError` (`crates/api/src/error.rs`), `AccountingError` (`crates/domain/src/error.rs`), `AppError` (`crates/app`) | **Exists** (safe user messages, stable codes) |
| **Request ID** | `accounting` CLI has `--request-id` (`apps/tools/src/cli.rs`); HTTP server has no `x-request-id` middleware | **Partial** (missing in HTTP/Axum) |
| **Distributed tracing** | `tracing` spans not instrumented on HTTP/DB/use-cases; no OpenTelemetry | **Missing** |
| **Metrics** | No Prometheus/metrics endpoint or counters/histograms | **Missing** |
| **Health checks** | `GET /health` liveness (`crates/api/src/health.rs`); no `/ready` DB readiness check | **Partial** |
| **Frontend monitoring** | No global `window.onerror` / `unhandledrejection` / API correlation reporter | **Missing** |
| **Database monitoring** | `ClientPool` LRU (`crates/store-sqlite/src/pool.rs`); no query duration or pool stats | **Missing** |
| **Background job monitoring** | No background job runner; `sync_outbox` in SQLite only | **Not Applicable / Minimal** |
| **Audit trail** | Immutable `audit_logs` (`migrations/client/0003_audit_logs.sql`, triggers `0007`, `crates/api/src/audit_logs.rs`, `AdminView`) | **Exists** |
| **Diagnostic access control** | `RequireSystemAdmin` & RBAC guards (`crates/api/src/auth.rs`) | **Exists** (needs explicit tests for diagnostic endpoints) |

---

## 2. Security & Reliability Risks
1. **No HTTP Request Correlation**: Failed HTTP requests cannot be traced from browser -> Axum -> SQLite.
2. **No `/ready` Check**: `/health` returns `ok` even if `registry.db` is locked or unreachable.
3. **No Frontend Error Capture**: Unhandled JS/API errors are silent unless user opens DevTools.

---

## 3. Recommended Minimal Architecture & Sequence
- **Reuse**: `tracing` + `tracing-subscriber` (already in `Cargo.toml`), `ApiError`, `audit_logs`.
- **Phase 1 (Decide)**: Approve `docs/observability/IMPLEMENTATION_PLAN.md` (Axum `x-request-id` middleware, `/ready` DB check, JSON log toggle, lightweight in-memory metrics `/metrics`, frontend `errorReporter.ts`).
- **Phase 2–8**: Incremental vertical slices with negative cross-client tests.
