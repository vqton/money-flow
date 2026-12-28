# Research: Chặn 2 (2A..2C) Technical Decisions

## 1. `TT99_2025` vs `TT133_2016` COA Separation
- **Decision:** Keep `default_coa_seed()` as `TT99_2025` (backward compatible for existing tests) and add `default_coa_seed_for_regime(regime_code: &str)` used by `seed_accounts` (reading `company_profile.regime_code`). For `TT133_2016`, omit `621`, `622`, `623`, `627`, `641`, `521` and include `6421` (`Chi phí bán hàng`), `6422` (`Chi phí quản lý kinh doanh`), `154`.

## 2. Depreciation & Amortization Idempotency (`2B`)
- **Decision:** `asset_depreciation_runs` and `prepaid_amortization_runs` have `UNIQUE (company_id, period_code)` and `voucher_id`. Re-running in the same period replays `200 OK` (`replayed: true`) with the existing voucher without double-depreciating `accumulated_depreciation` / `amortized_amount`.

## 3. Statutory Vietnamese Payroll & Insurance Rates (`2C`)
- **Decision:** Default statutory rates (configurable per run if needed, `Decimal` exact):
  - Employee deductions: BHXH `8%`, BHYT `1.5%`, BHTN `1%` (`10.5%` total) on `insurance_salary`.
  - Employer contributions: BHXH `17.5%`, BHYT `3%`, BHTN `1%`, KPCĐ `2%` (`23.5%` total) on `insurance_salary`.
  - All lines (`Dr expense_account` = `gross + employer_ins`, `Cr 334` = `gross - emp_ins - pit`, `Cr 3383/3384/3386/3382`, `Cr 3335`) balance to `0` (`SUM(debit) == SUM(credit)`).

## 4. Direct Cash/Bank & E-Invoice Compatibility (`2A`)
- **Decision:** `vouchers` gets nullable `invoice_serial`, `invoice_no`, `invoice_date`, `partner_tax_code` columns so existing vouchers are unaffected while `POST /api/v1/accounting/vouchers` and `POST /api/v1/treasury/cash/transactions` can record e-invoice metadata for `GET /api/v1/tax/vat-ledger`.
