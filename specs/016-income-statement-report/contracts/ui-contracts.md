# UI & API Contracts: `016-income-statement-report`

- **Data Source**: `GET /api/v1/reports/income-statement?period_code={YYYY-MM}` (`reportingApi.incomeStatement(periodCode)`).
- **Exports**:
  - `GET /api/v1/reports/excel/b02-dn?period_code={YYYY-MM}` (`reportingApi.downloadExcel('b02-dn', { period_code })`)
  - `GET /api/v1/reports/htkk/bctc?as_of={YYYY-MM-DD}&period_code={YYYY-MM}`
