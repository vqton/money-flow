# DEVELOPER GUIDELINES

This document outlines the development standards for the project, ensuring safety, maintainability, and strict adherence to financial integrity.

---

## R1. Rust Style Guide
- **Naming Conventions**: Use `snake_case` for modules, functions, variables, and constants. Use `PascalCase` for types, structs, enums, and traits.
- **Module Structure**: Keep modules logical. Deep hierarchies should be avoided unless necessary.
- **Error Handling**:
  - Use custom error types (using `thiserror`) for domain-specific errors.
  - Use `anyhow` for top-level application entry points and CLI tools where context wrapping is preferred over structured error handling.
- **Mandatory Documentation Template (Business-Critical)**:
  Every business-critical function (especially those modifying `LedgerEntry` or `Balance`) must follow this template:
  ```rust
  /// # VAS Rationale
  /// [Clearly explain the business rule, VAS principle, or compliance requirement applied here.]
  ///
  /// # Arguments
  /// [Description of arguments]
  ///
  /// # Returns
  /// [Description of return value]
  ///
  /// # Panics/Errors
  /// [Document potential errors or panics]
  ```
- **Tooling**:
  - `rustfmt`: Use standard configuration.
  - `clippy`: Enabled in CI with `deny(warnings)`.

## R2. Testing Strategy
- **Testing Pyramid**:
  - **Unit Tests**: Mandatory for all domain logic. **100% coverage required** for `LedgerEntry` and `Balance` calculation logic.
  - **Integration Tests**: Required for all database interactions and SQL execution to ensure ACID compliance, using **real SQLite files** (never Testcontainers).
  - **Isolation, Sync & Crash Tests**: Required for DB-per-client + `company_id` tenant isolation, idempotent command sync (`Outbox`/`Inbox`), and crash mid-transaction recovery (`BEGIN IMMEDIATE`, gapless voucher numbering, `restore_epoch`).
  - **Property-based Tests**: Use `proptest` for all financial arithmetic to ensure robustness across ranges.
- **Coverage**: CI will fail if coverage for `LedgerEntry` and `Balance` is below 100%.

## R3. Financial Safety & Auditability
- **No Floating Point**: Absolutely no `f32` or `f64` for financial values. Use `rust_decimal` for all currency calculations (stored as `TEXT` in SQLite).
- **Atomic Audit Trail**: Every state mutation (`CREATE_VOUCHER`, `VOID_VOUCHER`, `PERIOD_CLOSE`, `PERIOD_REOPEN`, `BACKUP`) must execute an atomic insert into `audit_logs` inside the same `BEGIN..COMMIT` database transaction (`AGENTS.md` §4.4).

## R4. Documentation Standards (Recommended for New Modules/Migrations)
- **SQL Migrations (Recommended for new migrations)**:
  - Document new SQL migrations in `src/db/migrations/` (noting UP/DOWN behavior and ACID impact). Retrofitting existing files is not required.
- **Module Accountability (Recommended for new modules)**:
  - Include a brief module doc or `README.md` for new modules explaining purpose and side effects.
- **Single Source of Truth**: Mandatory invariants (500-line/file limit, no `unwrap()`/`expect()`, `clippy -D warnings`, 70/25/5 testing pyramid, `proptest`) are governed by [AGENTS.md](AGENTS.md) and [TESTING_STRATEGY.md](TESTING_STRATEGY.md).

## R5. Code Review Checklist
All PRs must be verified against this 5-point checklist:
1. **Does it break ACID compliance?** (Check SQL and transactional code)
2. **Is the VAS standard clearly referenced?** (Are business-critical functions documented with the template?)
3. **Are tests updated?** (Do they meet coverage and property-based testing requirements?)
4. **Are decimals handled?** (Any floating-point usage identified?)
5. **Is the documentation updated?** (Are crates/modules/migrations updated?)
