# Business Requirements Document (BRD): Full Statutory Chart of Accounts & Hierarchy (`020-full-statutory-coa-hierarchy`)

**Author:** Principal CFO / Chief Accountant Persona  
**Statutory Basis:** Vietnamese Accounting Law 88/2015/QH13 (Art. 22), Circular 99/2025/TT-BTC (Enterprise COA), Circular 133/2016/TT-BTC (SME COA)  
**Target Module:** `src/accounting_core/foundation.rs` + `migrations/client/0024_coa_hierarchy_and_flags.sql`

---

## 1. Executive Problem Statement

Currently `chart_of_accounts` in `money-flow` stores only a flat 5-column table (`account_code`, `company_id`, `name_vi`, `normal_balance`, `is_active`) and seeds only **51 accounts (`TT99_2025`) / 47 accounts (`TT133_2016`)**.

This blocks:
1. **FAST Business Online Tree-Grid UI:** Missing parent/Level-1 header accounts (`111, 112, 133, 138, 333, 338, 421, 511, 821`) and `parent_code` / `account_level` metadata.
2. **Statutory Completeness:** Missing core statutory accounts needed for real Vietnamese SME & Enterprise operations (`113, 121, 128, 136, 1381, 151, 212, 213, 217, 221, 222, 228, 229, 241, 243, 33311, 33312, 3332, 3333, 3337, 335, 336, 3381, 3387, 347, 352, 353, 4112, 4118, 418, 5112, 5113, 5118, 5211, 5212, 5213, 8212`).
3. **Posting & Control Guards:** No `is_detail` flag to prevent posting directly to summary parent accounts when child accounts exist, and no `is_debt_account` / `is_fx_tracked` flags for partner/FX enforcement.

---

## 2. Business & Statutory Rules

| ID | Rule | Rationale |
| :--- | :--- | :--- |
| **BR-COA-001** | **Full Statutory Seed per Regime (`TT99_2025` vs `TT133_2016`)** | `TT99_2025` seeds the complete Enterprise COA (~110+ accounts including `212, 213, 217, 221, 222, 243, 347, 521*, 621–627, 641, 642`). `TT133_2016` seeds the complete SME COA (~85+ accounts excluding `212, 213, 217, 221, 222, 243, 347, 521*, 621–627, 641` and including `6421, 6422`, `154` direct costing). |
| **BR-COA-002** | **Tree Hierarchy (`parent_code`, `account_level`)** | Every account has `account_level` (`1..=4`). Level-1 accounts have `parent_code = NULL`. Level 2+ accounts must reference an existing `parent_code` in the same client's `chart_of_accounts`. |
| **BR-COA-003** | **Summary vs Detail (`is_detail`) Leaf-Posting Rule** | Parent accounts with children (`is_detail = FALSE`) are aggregation nodes for Trial Balance / Financial Statements (`F01`, `B01`) and cannot be posted to directly on vouchers unless no children exist (or `is_detail = TRUE`). |
| **BR-COA-004** | **Control Flags (`is_debt_account`, `is_fx_tracked`)** | `131*`, `331*`, `136*`, `336*` carry `is_debt_account = TRUE`. Foreign-currency accounts (`1112`, `1122`, `1312`, `3312`) carry `is_fx_tracked = TRUE`. |
| **BR-COA-005** | **Normal Balance (`DEBIT` / `CREDIT` / `BOTH`)** | Statutory dual-nature accounts (`131`, `331`, `136`, `336`, `333`, `338`, `421`, `413`) support `BOTH` (Lưỡng tính) alongside `DEBIT` and `CREDIT` while maintaining backward compatibility for existing `DEBIT`/`CREDIT` checks. |
| **BR-COA-006** | **Idempotent Seed & Non-Destructive Lifecycle** | `POST /api/v1/accounting/accounts/seed` upserts statutory accounts (`ON CONFLICT (account_code) DO UPDATE` for metadata/hierarchy) without overwriting user-created custom leaf sub-accounts (`11211`, `13111`, etc.) or `is_active = FALSE` flags. Accounts with posted `voucher_lines` cannot be physically deleted — only deactivated (`is_active = FALSE`). |

---

## 3. Out of Scope (Deferred)

- Frontend FAST Business COA Tree-Grid & Modal UI (`ChartOfAccountsPage.tsx` upgrade — handled in a follow-up frontend feature after this backend core is verified).
- Automated migration of existing posted balances when splitting a parent account into new child accounts (`Chuyển phát sinh TK`).
