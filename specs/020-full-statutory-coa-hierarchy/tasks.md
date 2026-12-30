---
description: "Task list for feature 020-full-statutory-coa-hierarchy"
---

# Tasks: Full Statutory Chart of Accounts & Hierarchy

## Phase 1: Migration & TDD Tests (Red)

- [x] T001 Create client migration `migrations/client/0024_coa_hierarchy_and_flags.sql` (`name_en`, `parent_code`, `account_level`, `is_detail`, `is_debt_account`, `is_fx_tracked`, `is_system`)
- [x] T002 [P] Add unit tests in `src/accounting_core/coa_seed.rs` verifying `TT99_2025` (>= 100 accounts) and `TT133_2016` (>= 80 accounts), zero orphan `parent_code`, accurate `account_level`, and `is_detail` consistency
- [x] T003 [P] Create live PostgreSQL TDD integration test `tests/coa_hierarchy_integration.rs` covering `TT99_2025` vs `TT133_2016` seed, custom sub-account creation (`11211`), `422 DETAIL_ACCOUNT_REQUIRED` on summary `111`, `422` delete guard, and `PATCH` deactivate

## Phase 2: Statutory Seed & Hierarchy API

- [x] T004 Implement `src/accounting_core/coa_seed.rs` with full `TT99_2025` & `TT133_2016` statutory COA trees
- [x] T005 Implement `src/accounting_core/coa.rs` (`list_accounts`, `upsert_account`, `patch_account`, `delete_account`, `seed_accounts`), re-export in `foundation.rs`, and register routes in `src/lib.rs`
- [x] T006 Enforce `is_detail = TRUE` in `src/accounting_core/vouchers.rs` (`post_voucher_core_in_tx` & adjusting voucher) and update `validate_normal_balance` (`DEBIT | CREDIT | BOTH`)

## Phase 3: Docs, Verification & Review

- [x] T007 Update `docs/api/openapi.yaml` with `AccountDto` hierarchy/flag fields and `PATCH`/`DELETE /accounting/accounts/{account_code}`
- [x] T008 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo test --test coa_hierarchy_integration -- --ignored --nocapture`, and `/requesting-code-review`
