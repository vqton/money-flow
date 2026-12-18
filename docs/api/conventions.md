# REST/JSON API Conventions

## 1. Base URL & Versioning
- All endpoints are mounted under `/api/v1`.
- Monetary amounts (`rust_decimal::Decimal`) are serialized as **JSON strings** (e.g., `"1250000.0000"`), never floats.
- Dates use ISO-8601 (`YYYY-MM-DD`); timestamps use RFC-3339 UTC.

## 2. Authentication & Session
- **Mechanism:** HTTP-only `SameSite=Lax` session cookie issued by `POST /api/v1/auth/login`.
- **Identity:** `GET /api/v1/auth/me` returns `{ user_id, username, full_name, active_company_id, is_system_admin, tenant_role }`.
- **Client Switching:** `POST /api/v1/firm/clients/{company_id}/switch` updates server-side `active_company_id` (requires `status == "ACTIVE"`). Frontend must call `queryClient.clear()`.

## 3. Pagination, Filtering & Sorting
- **Query Params:** `?page=1&page_size=20&search=...&status=...&sort_by=...&sort_dir=asc|desc`
- **Response Envelope:**
```json
{
  "items": [],
  "total": 42,
  "page": 1,
  "page_size": 20
}
```

## 4. Error Response Standard
```json
{
  "code": "PERIOD_CLOSED",
  "message": "Kỳ kế toán 11/2026 đã khóa.",
  "details": {}
}
```
- `401`: `UNAUTHORIZED` / `SESSION_EXPIRED`
- `403`: `FORBIDDEN`
- `422`: `PERIOD_CLOSED`, `UNBALANCED_VOUCHER`, `NEGATIVE_STOCK`, `DUPLICATE_CODE`
