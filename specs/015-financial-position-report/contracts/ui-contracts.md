# UI & API Contracts: `015-financial-position-report`

- **Data Source**: `GET /api/v1/reports/balance-sheet?as_of={YYYY-MM-DD}` (`reportingApi.balanceSheet(effectiveAsOf)`).
- **Exports**:
  - `GET /api/v1/reports/excel/b01-dn?as_of={YYYY-MM-DD}` (`reportingApi.downloadExcel('b01-dn', { as_of })`)
  - `GET /api/v1/reports/excel/b02-dn?period_code={YYYY-MM}` (`reportingApi.downloadExcel('b02-dn', { period_code })`)
  - `GET /api/v1/reports/excel/b03-dn?as_of={YYYY-MM-DD}` (`reportingApi.downloadExcel('b03-dn', { as_of })`)
  - `GET /api/v1/reports/htkk/bctc?as_of={YYYY-MM-DD}&period_code={YYYY-MM}` (`reportingApi.downloadHtkkBctcXml(effectiveAsOf, periodCode)`)
- **Component Props**:
  - `FinancialStatementsPage({ activePeriod, onOpenGeneralLedger }: { activePeriod: string; onOpenGeneralLedger?: () => void })` (optional `onOpenGeneralLedger` keeps all existing tests backward-compatible).
