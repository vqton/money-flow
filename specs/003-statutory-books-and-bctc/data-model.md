# Data Model & DTOs: Chặn 1

No database migrations required. All monetary fields use `rust_decimal::Decimal`.

- **OpeningBalancesRequest**: `{ posting_date?: NaiveDate, idempotency_key?: String, rows: Vec<{ code: String, debit: Decimal, credit: Decimal }> }`
- **GeneralLedgerResponse**: `{ from_date, to_date, account_code?, opening_debit, opening_credit, period_debit, period_credit, closing_debit, closing_credit, entries: Vec<GeneralLedgerEntryDto> }`
- **BalanceSheetDto (`B 01-DN`)**: preserves `{ as_of, total_assets, total_liabilities, total_equity, is_balanced }` + adds `fiscal_year_start: NaiveDate` and `lines: Vec<BalanceSheetLineDto>` (`code`, `name_vi`, `opening_amount`, `closing_amount`).
- **IncomeStatementDto (`B 02-DN`)**: preserves all existing fields + adds `prior_period: Option<IncomeStatementSummaryDto>`.
- **CashFlowStatementDto (`B 03-DN`)**: `{ from_date, to_date, operating_cash_flow, investing_cash_flow, financing_cash_flow, net_cash_flow, opening_cash, closing_cash, is_reconciled, lines: Vec<CashFlowLineDto> }`.
- **FinancialNotesDto (`B 09-DN`)**: `{ as_of, period_code, company, cash_breakdown, receivables_payables, inventory_summary, fixed_assets, taxes, equity, pnl_breakdown }`.
