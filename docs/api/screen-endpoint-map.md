# Screen-to-Endpoint Mapping

| Screen ID | Screen Name | Backend Endpoint(s) |
|---|---|---|
| `AUTH-001` | Login / Logout | `POST /api/v1/auth/login`, `GET /api/v1/auth/me`, `POST /api/v1/auth/logout` |
| `AUTH-002` | Profile & Password | `POST /api/v1/auth/change-password` |
| `FIRM-DASH-001`, `FIRM-CLI-001..002` | Firm Dashboard & Clients | `GET /api/v1/firm/clients`, `POST /api/v1/firm/clients/{id}/switch` |
| `FIRM-ONB-001` | Client Onboarding | `POST /api/v1/firm/clients` |
| `FIRM-OPS-001`, `FIRM-AUD-001`, `FIRM-SET-001` | Firm Ops, Audit, Settings | `GET /api/v1/ops/readiness`, `GET /api/v1/firm/audit`, `PUT /api/v1/firm/settings` |
| `ACC-DASH-001` | Client Workspace | `GET /api/v1/accounting/dashboard` |
| `ACC-SET-001..004` | Company, Periods, CoA, Opening | `GET/PUT /api/v1/accounting/config`, `GET/POST /api/v1/accounting/periods/{code}/close|reopen`, `GET /api/v1/accounting/accounts`, `POST /api/v1/accounting/opening-balances` |
| `ACC-MDM-001..003` | Partners, Items, Warehouses | `GET/POST /api/v1/accounting/partners`, `/items`, `/warehouses` |
| `ACC-GL-001..006` | Vouchers, GL, Trial Balance, Close | `GET/POST /api/v1/accounting/vouchers`, `POST .../reverse`, `GET /api/v1/accounting/reports/trial-balance`, `POST /api/v1/accounting/periods/{code}/close` |
| `ACC-CASH-001..002` | Cash & Bank | `GET/POST /api/v1/accounting/cash` |
| `ACC-PUR-001..002`, `ACC-SAL-001..002` | Purchasing & Sales | `GET/POST /api/v1/accounting/purchases`, `/sales` |
| `ACC-INV-001..002`, `ACC-INV-004` | Inventory & Valuation | `GET/POST /api/v1/accounting/inventory`, `POST /api/v1/accounting/inventory/valuation` |
| `ACC-ARAP-001`, `ACC-TAX-001`, `ACC-REP-001` | AR/AP, VAT, Financial Statements | `GET /api/v1/accounting/reports/ar-ap`, `/vat`, `/financial-statements` |
| `ACC-DOC-001`, `ACC-AUD-001` | Documents & Client Audit | `GET/POST /api/v1/accounting/documents`, `GET /api/v1/accounting/audit` |
| `ACC-CON-001`, `ACC-SVC-001` | Construction & Services | `GET/POST /api/v1/accounting/construction/projects`, `/services/contracts` |
