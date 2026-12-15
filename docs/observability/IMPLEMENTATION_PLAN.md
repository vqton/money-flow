# Phase 1 — Observability & Diagnostics Implementation Plan (`money-flow`)

## 1. Current Architecture
- **Backend (`apps/server`, `crates/api`, `crates/store-sqlite`)**: Axum 0.8 + `tracing` / `tracing-subscriber` (`EnvFilter`) + `ApiError` + `ClientPool` (`rusqlite` DB-per-client `{MST}.db` + `registry.db`).
- **Frontend (`frontend/`)**: Svelte 5 + Vite 6 + `apiRequest` (`frontend/src/api/client.ts`).
- **Audit**: Immutable `audit_logs` (`0003_audit_logs.sql`, triggers `0007`) + `AdminView` Audit Trail.

---

## 2. Gaps to Fix & Minimal Proposed Solution

| Gap | Minimal Solution (Reuse First) | Dependencies |
|---|---|---|
| **Structured Logging** | Add `LOG_FORMAT=json\|pretty` toggle using existing `tracing-subscriber` (`fmt().json()`) + `env!("CARGO_PKG_VERSION")` | Reuse `tracing-subscriber` (add `"json"` feature if needed, or structured fields) |
| **HTTP Request ID** | Axum middleware reading/validating `x-request-id` (ASCII alphanumeric/dash `<= 64` chars, else generate UUIDv4), attaching to `tracing::info_span!` and response header | None (`axum` + `uuid`) |
| **Readiness (`/ready`)** | `GET /ready` verifying `registry.db` connectivity (`SELECT 1`); returns `200` or `503` without leaking DB details | None |
| **Metrics (`/metrics`)** | Lightweight atomic counters (`requests_total`, `errors_total`, `uptime_seconds`) exposed at `GET /metrics` (Prometheus text format, `RequireSystemAdmin` or internal-only) | None (zero new crates) |
| **Frontend Monitoring** | `frontend/src/lib/errorReporter.ts` capturing `window.onerror` + `unhandledrejection` + `apiRequest` failures (redacting tokens/passwords, attaching `x-request-id`) | None |
| **System Operations UI** | Admin-only **Vận hành hệ thống** section in `AdminView.svelte` showing `/health`, `/ready`, `/metrics`, and Audit Trail | None |

**Rejected Dependencies:** No custom monitoring platform, no Sentry SaaS SDK (on-premise air-gapped requirement), no heavy OpenTelemetry collector stack in Phase 1.

---

## 3. Files Expected to Change
- `apps/server/src/main.rs` (`LOG_FORMAT` + `tracing` span)
- `crates/api/src/health.rs` (`/ready` + `/metrics` atomic counters)
- `crates/api/src/lib.rs` (`x-request-id` middleware + `/ready` + `/metrics` routes)
- `frontend/src/lib/errorReporter.ts` & `frontend/src/api/client.ts` (`x-request-id` header)
- `frontend/src/views/AdminView.svelte` (**Vận hành hệ thống** panel)

---

## 4. Security Considerations
- Validate incoming `x-request-id` (reject control chars / oversized strings).
- Never log passwords, bearer tokens, or full accounting payloads.
- Gate `/metrics` and diagnostic views behind `RequireSystemAdmin`; add negative cross-client tests.

---

## 5. Implementation Order & Acceptance Criteria
1. **Slice A (Phase 2)**: `x-request-id` middleware + structured logging + tests.
2. **Slice B (Phase 3)**: `/ready` DB check + `/metrics` atomic counters + tests.
3. **Slice C (Phase 6–7)**: Frontend `errorReporter.ts` + `AdminView` **Vận hành hệ thống** panel.

**Acceptance:** `cargo fmt --check`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `frontend` `check`/`test`/`build` all pass.
