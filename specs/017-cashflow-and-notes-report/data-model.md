# Data Model: `017-cashflow-and-notes-report`

All monetary and quantity fields remain exact decimal `string`s (`NUMERIC(18,4)` / `rust_decimal::Decimal`).

## 1. Existing Backend DTOs (`frontend/src/api/client.ts`)
- **CashFlowStatementDto**:
  - `from_date`, `to_date`
  - `operating_cash_flow` (`20`), `investing_cash_flow` (`30`), `financing_cash_flow` (`40`)
  - `net_cash_flow` (`50`), `opening_cash` (`60`), `closing_cash` (`70`)
  - `is_reconciled: boolean`
  - `lines: Array<{ code: string; name_vi: string; amount: string }>`
- **FinancialNotesDto**:
  - `as_of`, `period_code`
  - `company: { company_id, legal_name, regime_code, fiscal_year_start_month, functional_currency } | null`
  - `cash_breakdown: NoteAccountBalanceDto[]`
  - `fixed_assets: NoteAccountBalanceDto[]`
  - `inventory_summary: Array<{ sku: string; name: string; qty_on_hand: string; total_value: string }>`
  - `taxes: NoteAccountBalanceDto[]`
  - `equity: NoteAccountBalanceDto[]`
  - `pnl_breakdown: IncomeStatementDto`

## 2. UI Presentation Row (`CashFlowDisplayRow`)
- `code: string` (`'SEC-1'`, `'01'`..`'70'`)
- `name_vi: string`
- `note_ref?: string` (`'V.01'` on `'60'`, `'70'`)
- `amount: string`
- `is_section_header?: boolean`
- `is_total: boolean` (`'20'`, `'30'`, `'40'`, `'50'`, `'60'`, `'70'`)
- `account_hint?: string`
