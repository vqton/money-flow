# Wave 7 Plan: Backend/API Contract & OpenAPI Integration

**Goal:** Establish OpenAPI 3.1 as the single source of truth for REST/JSON contracts between Actix Web (`src/`) and React (`frontend/src/api/`), generate TypeScript types, and map every screen to its backend endpoints.

## Tasks

1. **API Conventions & Error Standard (`docs/api/conventions.md`)**
   - **Pagination:** `?page=1&page_size=20` → `{ items: T[], total: number, page: number, page_size: number }`.
   - **Filtering & Sorting:** `?search=...&status=...&sort_by=...&sort_dir=asc|desc`.
   - **Error Response:** `{ code: string, message: string, details?: Record<string, string> }` (`401` Unauthorized, `403` Forbidden, `422` Unprocessable Entity e.g. `PERIOD_CLOSED`, `UNBALANCED_VOUCHER`, `NEGATIVE_STOCK`).
   - **Auth/Session:** HTTP-only `SameSite=Lax` session cookie; `GET /api/v1/auth/me` returns `{ user_id, username, full_name, active_company_id, is_system_admin, tenant_role }`.

2. **OpenAPI 3.1 Contract (`docs/api/openapi.yaml`)**
   - Define schemas (`Decimal` serialized as `string`, dates as ISO `YYYY-MM-DD`) and paths for:
     - `/api/v1/auth/*`
     - `/api/v1/firm/*`
     - `/api/v1/accounting/setup/*` (`periods`, `accounts`, `opening-balances`, `config`)
     - `/api/v1/accounting/mdm/*` (`partners`, `items`, `warehouses`)
     - `/api/v1/accounting/vouchers/*`
     - `/api/v1/accounting/cash/*`, `/purchases/*`, `/sales/*`, `/inventory/*`
     - `/api/v1/accounting/reports/*` (`trial-balance`, `general-ledger`, `ar-ap`, `vat`, `financial-statements`)

3. **TypeScript Type Generation (`frontend/src/api/schema.d.ts`)**
   - Configure `openapi-typescript` (or `npx openapi-typescript docs/api/openapi.yaml -o frontend/src/api/schema.d.ts`) so `frontend/src/api/client.ts` uses generated types.

4. **Screen-to-Endpoint Mapping (`docs/api/screen-endpoint-map.md`)**
   - Map all 39 implemented screens (`D14`) to their exact `METHOD /api/v1/...` endpoints.
