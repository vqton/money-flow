# Implementation Plan: Full Statutory Chart of Accounts & Hierarchy (`020-full-statutory-coa-hierarchy`)

**Branch**: `020-full-statutory-coa-hierarchy` | **Date**: 2026-12-30 | **Spec**: [spec.md](file:///d:/money-flow/specs/020-full-statutory-coa-hierarchy/spec.md)

## Summary

Upgrade `chart_of_accounts` with hierarchy (`parent_code`, `account_level`), leaf-posting guard (`is_detail`), control flags (`is_debt_account`, `is_fx_tracked`), bilingual `name_en`, and `is_system`; seed the complete statutory `TT99_2025` (~110+ accounts) and `TT133_2016` (~85+ accounts) COAs; enforce `is_detail = TRUE` in `post_voucher_core_in_tx` and `adjust_voucher`; and add `PATCH`/`DELETE` lifecycle endpoints.

## Technical Context

- **Language/Framework**: Rust (2024 edition), Actix-web, SQLx (`PgPool`), PostgreSQL 16+.
- **Module Size Limit**: Extract COA seed & handlers into `src/accounting_core/coa_seed.rs` and `src/accounting_core/coa.rs` (re-exporting in `foundation.rs`) so all `.rs` files remain `< 500` production lines.
- **Backward Compatibility**: Any account with no seeded children (`131`, `331`, `156`, `211`, `642` in TT99) keeps `is_detail = TRUE` so all existing tests and demo seeds continue passing.

## Architecture & File Map

- `migrations/client/0024_coa_hierarchy_and_flags.sql`: Add `name_en`, `parent_code`, `account_level`, `is_detail`, `is_debt_account`, `is_fx_tracked`, `is_system` + index.
- `src/accounting_core/coa_seed.rs`: `CoaSeedEntry`, `full_coa_seed_for_regime(regime_code)` + unit tests (`TT99_2025` >= 100 accounts, `TT133_2016` >= 80 accounts, zero orphan `parent_code`, valid `account_level`).
- `src/accounting_core/coa.rs`: `AccountDto`, `list_accounts`, `upsert_account` (parent validation, level calc, parent `is_detail` flip), `patch_account`, `delete_account` (blocks system/child/posted-line accounts), `seed_accounts` (idempotent upsert preserving custom & inactive accounts).
- `src/accounting_core/foundation.rs`: Re-export COA handlers & `default_coa_seed` / `default_coa_seed_for_regime` delegating to `coa_seed`.
- `src/accounting_core/vouchers.rs`: Enforce `is_detail = TRUE` in `post_voucher_core_in_tx` and `post_adjusting_voucher`.
- `src/lib.rs`: Register `patch_account` and `delete_account`.
- `docs/api/openapi.yaml`: Update `/accounting/accounts` & add `/accounting/accounts/{account_code}`.
- `tests/coa_hierarchy_integration.rs`: Live PostgreSQL contract test (`TT99_2025` vs `TT133_2016` seed counts, custom child creation, `422` posting to parent `111`, `422` deleting in-use/system account, `PATCH` deactivate).
