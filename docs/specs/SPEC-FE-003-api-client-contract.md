# SPEC-FE-003: Typed API Client Contract

**Status:** `Draft` | **Module:** `FE` (`frontend/`) | **Phase:** `P1`

## 1. DTO & Route Inventory (`crates/api/src/`)
- `auth.rs`: `/api/v1/auth/login`, `/logout`, `/me`, `/api/v1/admin/users`, `/companies`, `/companies/{id}/assign`
- `gl.rs`: `/api/v1/companies/{id}/vouchers*`, `/periods/{ym}/close|reopen`, `/reports/trial-balance`
- `cash/`: `/api/v1/companies/{id}/cash/*`
- `ap.rs`, `ar.rs`: `/api/v1/companies/{id}/ap/*`, `/ar/*`
- `inv_fa_cost.rs`: `/api/v1/companies/{id}/inv/*`, `/fa/*`, `/cost/*`
- `tax_pay.rs`: `/api/v1/companies/{id}/tax/*`, `/pay/*`
- `close_practice.rs`: `/api/v1/companies/{id}/close/*`, `/practice/*`
- `einv.rs`: `/api/v1/companies/{id}/einv/*`
- `setup_reports.rs`: `/api/v1/companies/{id}/settings`, `/opening-balances`, `/reports/b01-dn`, `/reports/b02-dn`

### TypeScript Generation Options (`OQ-FE-04`)
| Option | Tool | Effect |
|---|---|---|
| **A** | `ts-rs` (`#[derive(TS)]`) | Zero-runtime Rust derive; generates `frontend/src/api/types.gen.ts` directly via `cargo test` |
| **B** | `utoipa` + `openapi-typescript` | Generates OpenAPI 3.1 JSON + TS types; heavier macro annotations on every handler |

> **Open Question `OQ-FE-04`:** Choose Option A (`ts-rs`) or Option B (`utoipa` + `openapi-typescript`).

---

## 2. Stable Error Codes (`crates/api/src/error.rs`)
| Error Variant | Code String | HTTP Status | Retryable |
|---|---|---|---|
| `AccountingError::PeriodClosed` | `PERIOD_CLOSED` | `422` | No |
| `AccountingError::ThreeWayMatchMismatch` | `THREE_WAY_MATCH_MISMATCH` | `422` | No |
| `AccountingError::CreditLimitExceeded` | `CREDIT_LIMIT_EXCEEDED` | `422` | No |
| `AccountingError::NegativeCashBalance` | `NEGATIVE_CASH_BALANCE` | `422` | No |
| `AccountingError::Unbalanced` / `TooFewLines` / `DualSide` / `ZeroLine` | `INVALID_VOUCHER` | `400` | No |
| `AppError::Unauthorized` | `UNAUTHORIZED` | `401` | No (re-login) |
| `AppError::Forbidden` | `FORBIDDEN` | `403` | No |
| `AppError::Conflict` | `CONFLICT` | `409` | No (resolve) |
| `AppError::Storage` / `StoreError` | `INTERNAL_ERROR` | `500` | Yes (backoff) |

### JSON Error Body
```json
{
  "code": "PERIOD_CLOSED",
  "message": "accounting period 2026-11 is closed",
  "field_path": "posting_date",
  "details": null,
  "request_id": "req-0192a"
}
```

---

## 3. Client Error Handling Table
| Status | Client Action |
|---|---|
| `401` | Clear `session_token` (keep encrypted `idb` drafts/outbox), redirect `/login`, resume after login |
| `403` | Show role-denied banner with action name, no retry, log to sync log |
| `422` | Show invariant toast + highlight `field_path` cell |
| `409` | Trigger `SPEC-FE-001` sync conflict flow |
| `5xx` / Network | Switch to `OFFLINE` state, retry idempotent commands with exponential backoff |
| `429` | Respect `Retry-After` header, retry with backoff |

---

## 4. Client Module Contract
- Attaches `Authorization: Bearer <token>`, `X-Company-Id`, and `Idempotency-Key` (on `POST` mutations).
- `AbortController` timeout (`15s` default).
- Retries **only** on `GET` or `POST` with `Idempotency-Key` when status is `5xx` / `429` / network error.
