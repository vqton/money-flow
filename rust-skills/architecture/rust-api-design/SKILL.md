---
name: rust-api-design
description: >
  Design HTTP/REST API boundaries in Rust with explicit DTOs, anti-corruption
  ApiError mapping, server-derived identity, and idempotency keys.
---

# Rust API & HTTP Boundary Design

**Toolchain:** `rustc 1.100.0` (Edition `2024`, `stable`) | **Layer:** `Architecture`

## 1. Objective

Enable AI agents to design clean HTTP/REST transport boundaries in Rust—separating wire DTOs from domain models, mapping domain errors to deterministic HTTP status codes via an anti-corruption layer, and validating payloads before side effects.

## 2. When to Use

- Writing Axum / Actix / Hyper handlers, request/response DTOs, and error mappers.
- Implementing auth extractors (`RequireAdmin`, `SessionUser`) and server-derived actor identity.
- Enforcing idempotency on mutating endpoints.

## 3. Core Concepts

### General Architecture Principles
- **Anti-Corruption Layer (ACL):** HTTP DTOs and status codes belong strictly to the transport layer; never expose internal database schemas or stack traces in JSON responses.
- **Validation Order:** Authenticate/authorize -> parse DTO -> convert to validated domain types -> execute use-case -> map result/error to response DTO.
- **Server-Derived Identity & Time:** Never trust client-supplied `actor`, `created_by`, or timestamps for security/audit fields; derive them from verified server sessions and server clocks.

### Rust-Specific Implementation Rules
- **Separate `dto/` from `domain/`:** Keep `#[derive(Serialize, Deserialize)]` wire structs in `api::dto` and convert via `TryFrom<RequestDto> for DomainCommand`.
- **`ApiError` Mapping (`From<AppError> for ApiError`):** Implement `IntoResponse` (in Axum) or a single `to_http_status(&self) -> (u16, &'static str)` mapper so handlers never hand-roll ad-hoc status codes.
- **Typed Role Extractors:** Encode authorization requirements in extractor types (`RequireRole<Admin>`) rather than repeating `if !user.is_admin()` inside every handler body.

## 4. Engineering Principles

- **Thin Handlers:** Handlers only extract auth + DTO, call one `app` use-case, and return `Result<ResponseDto, ApiError>`.
- **Consistent Error Envelope:** Every non-2xx response uses one structured JSON error shape (`code`, `message`).
- **Idempotency for Mutating Commands:** Support an explicit idempotency key (e.g., UUID) when retries can occur.

## 5. Implementation Guidelines

1. Define `Create*Request` / `*Response` DTOs in `api/src/dto/`.
2. Map `DomainError` / `AppError` variants exhaustively in one `ApiError` module (400/422 for validation/invariant failures, 401/403 for auth, 404 for missing, 409 for conflict, 500 for unexpected internal errors without leaking internals).
3. Derive actor identity from a verified session extractor, ignoring any actor field in the JSON body.
4. Cover every new or modified route with integration tests.

## 6. Code Examples

### Correct Implementation

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    InvalidInput(String),
    Unauthorized,
    NotFound,
    Conflict(String),
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: u16,
    pub code: &'static str,
    pub message: String,
}

/// Anti-corruption layer: exhaustive mapping from `AppError` to HTTP status + safe message.
impl From<AppError> for ApiError {
    fn from(err: AppError) -> Self {
        match err {
            AppError::InvalidInput(msg) => Self {
                status: 422,
                code: "VALIDATION_ERROR",
                message: msg,
            },
            AppError::Unauthorized => Self {
                status: 401,
                code: "UNAUTHORIZED",
                message: "authentication required".to_string(),
            },
            AppError::NotFound => Self {
                status: 404,
                code: "NOT_FOUND",
                message: "resource not found".to_string(),
            },
            AppError::Conflict(msg) => Self {
                status: 409,
                code: "CONFLICT",
                message: msg,
            },
            AppError::Internal => Self {
                status: 500,
                code: "INTERNAL_ERROR",
                message: "internal server error".to_string(),
            },
        }
    }
}
```

### Incorrect Implementation

```rust
// Anti-pattern: leaking raw internal DB/driver errors directly to HTTP callers
// and trusting client-supplied `actor`.
pub fn handle_bad(client_actor: &str, db_err: &str) -> (u16, String) {
    (500, format!("actor={client_actor} failed: {db_err}"))
}
```

### Why Different

The `From<AppError> for ApiError` mapper matches exhaustively, returns stable machine-readable `code` strings (`VALIDATION_ERROR`, `CONFLICT`), and suppresses internal details on `500` responses.

### Practical Example

```rust
pub struct CreateItemDto {
    pub title: String,
}

pub struct CreateItemCommand {
    pub title: String,
    pub actor_id: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ValidationFailure(pub &'static str);

pub fn bind_create_command(
    dto: CreateItemDto,
    verified_actor_id: u64,
) -> Result<CreateItemCommand, ValidationFailure> {
    let trimmed = dto.title.trim();
    if trimmed.is_empty() {
        return Err(ValidationFailure("title cannot be empty"));
    }
    Ok(CreateItemCommand {
        title: trimmed.to_string(),
        actor_id: verified_actor_id,
    })
}
```

## 7. Anti-patterns

- **Exposing Domain Structs Directly as Wire JSON:** Tightly couples API compatibility to internal refactors.
- **SQL or Business Invariant Logic in Handlers:** Duplicates rules and bypasses `app` tests.
- **Leaking Internal Error Strings in 500 Responses:** Exposes table names, file paths, or driver details to attackers.
- **Trusting Client `user_id` / `created_by` Fields:** Enables trivial privilege escalation / audit spoofing.

## 8. Decision Rules

| Condition / Tradeoff | Choice | Rationale |
|---|---|---|
| Domain/invariant validation failure | `422 Unprocessable Entity` | Semantically distinct from malformed JSON (`400`). |
| Duplicate idempotency key / state conflict | `409 Conflict` | Clear retry/conflict signal to clients. |
| Unexpected infrastructure failure | `500` with generic message + server log | Protects internal topology. |
| Auth / role checks across routes | Typed extractor | Cannot be forgotten per-handler. |

## 9. Verification

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## 10. References

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [HTTP Semantics — RFC 9110 Status Codes](https://www.rfc-editor.org/rfc/rfc9110.html#name-status-codes)

## 11. Related Skills

- `rust-clean-architecture` — Keeping `api` as a thin outer adapter.
- `rust-error-handling` — Designing `AppError` enums cleanly.
- `rust-security` — Server-derived identity and input validation.
