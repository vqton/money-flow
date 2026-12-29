# Data Model: `015-financial-position-report`

All monetary amounts remain exact decimal `string`s (`NUMERIC(18,4)` / `rust_decimal::Decimal`).

## 1. Existing Backend DTO (`BalanceSheetDto`)
- `regime_code?: string` (`'TT99_2025' | 'TT133_2016'`)
- `form_code?: string` (`'B 01-DN' | 'B01a-DNN'`)
- `as_of: string` (`YYYY-MM-DD`)
- `fiscal_year_start?: string` (`YYYY-MM-DD`)
- `total_assets: string`
- `total_liabilities: string`
- `total_equity: string`
- `is_balanced: boolean`
- `lines?: BalanceSheetLineDto[]`
  - `code: string` (statutory line code, e.g. `'100'`, `'110'`, `'131'`, `'270'`, `'300'`, `'400'`, `'440'`)
  - `name_vi: string`
  - `opening_amount: string` (`Số đầu năm`)
  - `closing_amount: string` (`Số cuối năm`)

## 2. UI Presentation State (`FinancialStatementsPage`)
- **ReportParamsState**:
  - `customAsOf: string | null` (falls back to `periodEndDate(activePeriod)`)
  - `hideZeroRows: boolean` (default `false`)
  - `negativeInParens: boolean` (default `true`)
- **DrillDownLineState**:
  - `line: BalanceSheetLineDto | null`
  - `accountHint?: string`
- **ActiveTabState**:
  - `'bs' | 'pl' | 'notes' | 'cf'` (controlled so clicking `Thuyết minh` switches directly to `'notes'`).
