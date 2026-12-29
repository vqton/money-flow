# UI & API Contracts: `017-cashflow-and-notes-report`

- **Cash Flow Data Source**: `GET /api/v1/reports/cash-flow?from_date={YYYY-MM-DD}&to_date={YYYY-MM-DD}` (`reportingApi.cashFlow(fromDate, asOf)`).
- **Financial Notes Data Source**: `GET /api/v1/reports/financial-notes?as_of={YYYY-MM-DD}&period_code={YYYY-MM}` (`reportingApi.financialNotes(asOf, periodCode)`).
- **Regime Form Codes**:
  - `TT99_2025`: `B 03-DN`, `B 09-DN`
  - `TT133_2016`: `B03-DNN`, `B09-DNN`
