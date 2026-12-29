# Data Model: Regime-Aware Statutory Reports, Tax Finalization XML, and Verifiable Backup Core

**Feature**: `012-regime-reports-and-backup`

No new SQL migrations are required; all persistence uses existing `company_profile`, `vouchers`, `voucher_lines`, `payroll_runs`, `payroll_adjustments`, and `audit_logs` tables.

## Domain & DTO Entities

### 1. `BalanceSheetDto` & `IncomeStatementDto` (Regime Extensions)
- `regime_code: String` (`"TT99_2025"` or `"TT133_2016"`)
- `form_code: String` (`"B 01-DN"` / `"B 02-DN"` for `TT99_2025`; `"B01a-DNN"` / `"B02-DNN"` for `TT133_2016`)

### 2. `Cit03TndnSummary` (`03/TNDN`)
- `company_id: String` (10 or 13 digit MST)
- `tax_year: i32` (`2000..=2100`)
- `accounting_profit_before_tax: Decimal`
- `taxable_income: Decimal` (`>= 0`)
- `cit_rate: Decimal` (`> 0`)
- `cit_payable: Decimal` (`>= 0`)
- `posted_cit_8211: Decimal`

### 3. `Pit05QttSummary` (`05/QTT-TNCN`)
- `company_id: String`
- `tax_year: i32`
- `total_employees: i64`
- `total_gross_income: Decimal`
- `total_insurance_deduction: Decimal`
- `total_pit_withheld: Decimal`

### 4. `ClientBackupBundle` & `BackupManifest`
- `BackupManifest`:
  - `version: String` (`"1.0"`)
  - `company_id: String` (MST)
  - `regime_code: String`
  - `created_at: DateTime<Utc>`
  - `created_by: i64`
  - `row_counts: BTreeMap<String, usize>`
  - `sha256_checksum: String` (64 lowercase hex chars)
- `ClientBackupData`:
  - `company_profile`, `accounts`, `periods`, `customers`, `suppliers`, `bank_accounts`, `warehouses`, `items`, `vouchers`, `voucher_lines`, `ar_ap_ledger`, `ar_ap_allocations`
