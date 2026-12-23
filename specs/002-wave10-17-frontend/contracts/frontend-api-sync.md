# Frontend API Contract Mapping (`client.ts` -> Backend)

| Feature | Frontend Method | Backend Endpoint |
|---|---|---|
| Live Dashboard KPIs (`UC-13`) | `reportingApi.dashboardKpis(asOf?)` | `GET /api/v1/reports/dashboard-kpis` |
| Sales Return (`UC-07`) | `tradingApi.postSalesReturn(body)` | `POST /api/v1/trading/sales-returns` |
| Multi-line Purchase (`UC-08`) | `tradingApi.postPurchaseInvoice(body)` | `POST /api/v1/trading/purchase-invoices` |
| Inventory Movements List | `inventoryApi.listMovements()` | `GET /api/v1/trading/movements` |
| Open Invoices (`UC-11`) | `treasuryApi.listOpenInvoices(partnerType, partnerId?)` | `GET /api/v1/treasury/ar-ap/open-invoices` |
| AR/AP Aging (`UC-11`) | `treasuryApi.arApAging(partnerType, asOf)` | `GET /api/v1/treasury/ar-ap/aging` |
| Bank GL Derivation (`UC-10`) | `treasuryApi.recordArReceipt` / `recordApPayment` | `POST /api/v1/treasury/ar/receipts` & `/ap/payments` (`bank_account_id`, `allocations`) |
| Fiscal-Year Close (`UC-14`) | `setupApi.closeFiscalYear(year)` | `POST /api/v1/accounting/fiscal-years/{year}/close` |
