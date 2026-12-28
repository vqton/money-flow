# Data Model: Chặn 2 (2A..2C)

## Migration `0015_master_data_and_einvoice.sql`
- `uoms (id, company_id, code, name, is_active, UNIQUE(company_id, code))`
- `departments (id, company_id, code, name, default_expense_account, is_active, UNIQUE(company_id, code))`
- `employees (id, company_id, code, full_name, department_id, base_salary NUMERIC(18,4), insurance_salary NUMERIC(18,4), dependents_count INT, is_active, UNIQUE(company_id, code))`
- `exchange_rates (id, company_id, currency_code, rate_date, rate NUMERIC(18,4), UNIQUE(company_id, currency_code, rate_date))`
- `ALTER TABLE vouchers ADD COLUMN IF NOT EXISTS invoice_serial VARCHAR(32) NULL, invoice_no VARCHAR(32) NULL, invoice_date DATE NULL, partner_tax_code VARCHAR(20) NULL;`

## Migration `0016_fixed_assets_and_prepaid.sql`
- `fixed_assets (id, company_id, code, name, asset_account, accum_account, expense_account, original_cost NUMERIC(18,4), accumulated_depreciation NUMERIC(18,4), useful_life_months INT, start_date DATE, is_active, UNIQUE(company_id, code))`
- `asset_depreciation_runs (id, company_id, period_code, voucher_id, total_amount NUMERIC(18,4), created_at, UNIQUE(company_id, period_code))`
- `prepaid_expenses (id, company_id, code, name, prepaid_account, expense_account, total_amount NUMERIC(18,4), amortized_amount NUMERIC(18,4), useful_life_months INT, start_date DATE, is_active, UNIQUE(company_id, code))`
- `prepaid_amortization_runs (id, company_id, period_code, voucher_id, total_amount NUMERIC(18,4), created_at, UNIQUE(company_id, period_code))`

## Migration `0017_payroll_and_cit.sql`
- `payroll_runs (id, company_id, period_code, voucher_id, total_gross NUMERIC(18,4), total_employer_ins NUMERIC(18,4), total_employee_ins NUMERIC(18,4), total_pit NUMERIC(18,4), total_net NUMERIC(18,4), created_at, UNIQUE(company_id, period_code))`
- `payroll_lines (id, payroll_run_id, company_id, employee_id, gross_salary NUMERIC(18,4), employee_ins NUMERIC(18,4), employer_ins NUMERIC(18,4), pit_amount NUMERIC(18,4), net_salary NUMERIC(18,4))`
- `cit_provision_runs (id, company_id, period_code, voucher_id, accounting_profit NUMERIC(18,4), non_deductible_expenses NUMERIC(18,4), loss_carryforward NUMERIC(18,4), tax_rate NUMERIC(18,4), cit_amount NUMERIC(18,4), created_at, UNIQUE(company_id, period_code))`
- `fx_revaluation_runs (id, company_id, period_code, voucher_id, currency_code, closing_rate NUMERIC(18,4), net_fx_diff NUMERIC(18,4), created_at, UNIQUE(company_id, period_code, currency_code))`
