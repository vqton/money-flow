# Feature Specification: Full Statutory Chart of Accounts & Hierarchy

**Feature Branch**: `020-full-statutory-coa-hierarchy`  
**Created**: 2026-12-30  
**Status**: Draft  
**Input**: Complete statutory COA seed for `TT99_2025` (Enterprise) and `TT133_2016` (SME) with parent-child hierarchy, `is_detail` leaf-posting guard, `is_debt_account` / `is_fx_tracked` control flags, bilingual `name_en`, and non-destructive lifecycle.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Full Regime-Specific Statutory COA Seed (Priority: P1)

As a Chief Accountant onboarding a client company under `TT99_2025` or `TT133_2016`, I want `POST /api/v1/accounting/accounts/seed` and `GET /api/v1/accounting/accounts` to provide the complete statutory Chart of Accounts (including Level-1 parent headers and Level-2/3 statutory sub-accounts) tailored to the company's accounting regime.

**Why this priority**: Both the FAST Business COA Tree-Grid UI and statutory reporting (`B01`, `B02`, `F01`, `Opening Balances`) require the complete statutory account tree.

**Independent Test**: Seed both a `TT99_2025` client and a `TT133_2016` client on PostgreSQL, call `GET /api/v1/accounting/accounts`, and verify Level-1 parents (`111, 112, 131, 133, 156, 331, 333, 338, 411, 421, 511, 642, 821, 911`), `TT99`-only accounts (`212, 213, 521*, 621..627, 641`), and `TT133`-specific accounts (`6421, 6422`, no `521/62x/641/212/213`).

**Acceptance Scenarios**:

1. **Given** an active `TT99_2025` client, **When** `POST /api/v1/accounting/accounts/seed` runs, **Then** all statutory Enterprise accounts (100+ accounts across classes `1`–`9`, including Level-1 headers and statutory sub-accounts) are seeded idempotently with `parent_code`, `account_level`, `is_detail`, `is_debt_account`, and `is_fx_tracked`.
2. **Given** an active `TT133_2016` client, **When** `POST /api/v1/accounting/accounts/seed` runs, **Then** SME accounts are seeded without `212, 213, 217, 221, 222, 243, 347, 521*, 621, 622, 623, 627, 641`, and with `6421` (`Chi phí bán hàng`) and `6422` (`Chi phí quản lý kinh doanh`) under `642`.
3. **Given** a client that already has custom leaf accounts (e.g. `11211`) or deactivated accounts (`is_active = false`), **When** `POST /api/v1/accounting/accounts/seed` runs again, **Then** custom accounts and `is_active` state are preserved without error.

---

### User Story 2 - Parent-Child Hierarchy & Custom Sub-Account Creation (Priority: P1)

As an Accountant, I want to create custom child accounts (e.g. `11211` under `1121`, or `1311` under `131`) with automatic `account_level` computation, automatic parent `is_detail = FALSE` flip, and validation that parent accounts exist.

**Why this priority**: Vietnamese accounting teams routinely add bank sub-accounts (`11211`, `11212`) and AR/AP sub-accounts (`1311`, `1312`).

**Independent Test**: Call `POST /api/v1/accounting/accounts` with `account_code: "11211"`, `parent_code: "1121"`; verify `account_level == 3`, `1121.is_detail == false`, and `11211.is_detail == true`.

**Acceptance Scenarios**:

1. **Given** an existing active account `1121` (`account_level = 2`), **When** creating `11211` with `parent_code: "1121"`, **Then** `11211` is created with `account_level = 3`, `is_detail = true`, and `1121` is updated to `is_detail = false` if `1121` has no posted lines blocking summary conversion (or allowed with warning/flag).
2. **Given** a non-existent `parent_code`, **When** creating a child account, **Then** the API returns `422 Unprocessable Entity`.

---

### User Story 3 - Leaf-Only Posting Guard & Non-Destructive Lifecycle (Priority: P2)

As a Chief Accountant, I want the voucher posting engine to block posting directly to summary parent accounts (`is_detail = FALSE`), and I want `PATCH /api/v1/accounting/accounts/{code}` / `DELETE /api/v1/accounting/accounts/{code}` (deactivate) to prevent physical deletion of any account referenced by posted `voucher_lines`.

**Why this priority**: Prevents corrupted Trial Balance / B01 rollups caused by mixing summary-level and leaf-level postings.

**Independent Test**: Attempt to post a voucher to `111` (`is_detail = false`) -> `422 DETAIL_ACCOUNT_REQUIRED`. Attempt to deactivate/delete an account with posted lines -> delete blocked (`422`), deactivation (`is_active = false`) succeeds.

**Acceptance Scenarios**:

1. **Given** a summary parent account `111` (`is_detail = false`), **When** posting a voucher or opening balance referencing `111`, **Then** the server rejects with `422 Unprocessable Entity`.
2. **Given** an account `1111` with posted `voucher_lines`, **When** `DELETE /api/v1/accounting/accounts/1111` is called, **Then** the server rejects with `422` (`ACCOUNT_IN_USE`), while `PATCH` setting `is_active = false` succeeds.

---

### Edge Cases

- **Backward compatibility with existing tests & demo seed:** Existing tests and `seed_demo_company.rs` post to `156`, `211`, `131`, `331`, `154`, `642` (on TT99). Any account that has **no** seeded children MUST remain `is_detail = TRUE`! Only accounts that actually have seeded children (e.g., `111` -> `1111, 1112`; `112` -> `1121, 1122`; `133` -> `1331, 1332`; `333` -> `3331..`; `338` -> `3382..`; `411` -> `4111..`; `421` -> `4211, 4212`; `511` -> `5111..`; `821` -> `8211..`; and `642` on `TT133_2016` -> `6421, 6422`) have `is_detail = FALSE`!
- **`BOTH` normal balance:** `131`, `331`, `136`, `336`, `333`, `338`, `413`, `421` can carry `BOTH` (`Lưỡng tính`) in `normal_balance` (or `DEBIT`/`CREDIT`/`BOTH` validated by `validate_normal_balance`).
- **System-locked statutory accounts:** Statutory accounts (`is_system = TRUE`) can have `name_vi`/`name_en`/`is_active` updated, but their `account_code` and `parent_code` cannot be deleted.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Client migration `migrations/client/0024_coa_hierarchy_and_flags.sql` MUST add `name_en VARCHAR(255) NOT NULL DEFAULT ''`, `parent_code VARCHAR(32) NULL`, `account_level SMALLINT NOT NULL DEFAULT 1`, `is_detail BOOLEAN NOT NULL DEFAULT TRUE`, `is_debt_account BOOLEAN NOT NULL DEFAULT FALSE`, `is_fx_tracked BOOLEAN NOT NULL DEFAULT FALSE`, and `is_system BOOLEAN NOT NULL DEFAULT FALSE` to `chart_of_accounts`.
- **FR-002**: `validate_normal_balance` MUST accept `"DEBIT"`, `"CREDIT"`, and `"BOTH"`.
- **FR-003**: `default_coa_seed_for_regime` MUST return the complete statutory COA tree for `TT99_2025` (~110+ accounts) and `TT133_2016` (~85+ accounts) with `parent_code`, `account_level`, `is_detail`, `is_debt_account`, `is_fx_tracked`, and `name_en`.
- **FR-004**: `POST /api/v1/accounting/accounts/seed` MUST idempotently upsert statutory accounts while preserving custom sub-accounts and existing `is_active` flags.
- **FR-005**: `GET /api/v1/accounting/accounts` MUST return all hierarchy and control fields ordered by `account_code ASC`.
- **FR-006**: `POST /api/v1/accounting/accounts` MUST validate `parent_code` existence, compute `account_level` (`parent.account_level + 1`, or `1` if root), set `is_detail = TRUE` on the new account, and flip `parent.is_detail = FALSE` if the parent has no posted `voucher_lines`.
- **FR-007**: `PATCH /api/v1/accounting/accounts/{code}` MUST allow updating `name_vi`, `name_en`, `is_debt_account`, `is_fx_tracked`, and `is_active` (with `CHIEF_ACCOUNTANT` / `ADMIN` guard).
- **FR-008**: `DELETE /api/v1/accounting/accounts/{code}` MUST block deletion (`422`) if `is_system = TRUE`, if child accounts exist, or if `voucher_lines` reference the account.
- **FR-009**: Voucher posting (`post_voucher_core_in_tx`) MUST reject posting to any account where `is_detail = FALSE` with `422 Unprocessable Entity`.

### Key Entities

- **ChartOfAccountEntry (`chart_of_accounts`)**: Statutory or custom GL account with hierarchy (`parent_code`, `account_level`), posting leaf guard (`is_detail`), control flags (`is_debt_account`, `is_fx_tracked`), and bilingual labels (`name_vi`, `name_en`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: `TT99_2025` seed creates >= 100 statutory accounts and `TT133_2016` seed creates >= 80 statutory accounts with zero orphan `parent_code` references.
- **SC-002**: Posting a voucher to a summary parent account (`111`, `112`, `411`, `511`) returns `422` while posting to leaf accounts (`1111`, `1121`, `131`, `156`, `4111`, `5111`) succeeds.
- **SC-003**: All existing unit and live PostgreSQL integration tests continue to pass 100% after `0024_coa_hierarchy_and_flags.sql`.
