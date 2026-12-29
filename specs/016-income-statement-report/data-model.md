# Data Model: `016-income-statement-report`

All monetary fields remain exact decimal `string`s (`NUMERIC(18,4)` / `rust_decimal::Decimal`).

## 1. Existing Backend DTO (`IncomeStatementDto`)
- `regime_code?: string` (`'TT99_2025' | 'TT133_2016'`)
- `form_code?: string` (`'B 02-DN' | 'B02-DNN'`)
- `period_code: string` (`YYYY-MM`)
- `gross_revenue?: string` (Line `01`)
- `revenue_deductions?: string` (Line `02`)
- `revenue: string` (Line `10`)
- `cogs: string` (Line `11`)
- `gross_profit: string` (Line `20`)
- `financial_income?: string` (Line `21`)
- `financial_expenses?: string` (Line `22`)
- `selling_expenses?: string` (Line `25`)
- `admin_expenses?: string` (Line `26`)
- `operating_expenses: string`
- `operating_profit?: string` (Line `30`)
- `other_income?: string` (Line `31`)
- `other_expenses?: string` (Line `32`)
- `cit_expense?: string` (Line `51`)
- `net_profit: string` (Line `60`)
- `prior_period?: IncomeStatementDto | null`

## 2. UI Presentation Row (`IncomeStatementLineRow`)
- `code: string` (`'01'`..`'60'`)
- `name_vi: string`
- `note_ref?: string` (`'VI.01'`..`'VI.10'`)
- `current_amount: string` (`Kỳ này`)
- `prior_amount: string` (`Kỳ trước`)
- `is_total: boolean` (`'10'`, `'20'`, `'30'`, `'40'`, `'50'`, `'60'`)
- `is_indented?: boolean`
- `account_hint?: string`
