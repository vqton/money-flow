# API & UI Contracts: UOM, Currency & Tax Setup

**Feature**: `034-uom-currency-tax-setup` | **Date**: 2026-12-30

## 1. `PATCH /api/v1/accounting/uoms/{id}`

- **Auth**: Authenticated user + `ActiveClient::resolve` (`401` if unauthenticated).
- **Body**: `{ name?: string, is_active?: boolean }`.
- **Validation**: Rejects empty `name` or empty patch body (`422`), returns `404` if UOM ID not found in active `company_id`.
- **Side Effect**: Inserts `audit_logs` (`action = "UPDATE_UOM"`, `entity_type = "uoms"`).

## 2. `GET /api/v1/accounting/exchange-rates`

- **Auth**: Authenticated user + `ActiveClient::resolve` (`401` if unauthenticated).
- **Query**: `currency_code?: 'USD' | 'EUR' | 'JPY'`
- **Response (`200 OK`)**: `ExchangeRateDto[]` ordered by `effective_date DESC, currency_code ASC`.

## 3. `POST /api/v1/accounting/exchange-rates`

- **Auth**: Authenticated user + `ActiveClient::resolve` (`401` if unauthenticated).
- **Body**: `{ currency_code: 'USD' | 'EUR' | 'JPY', effective_date: 'YYYY-MM-DD', rate: string }`
- **Validation**: `rate > 0`, `currency_code` in `USD | EUR | JPY` (`422` otherwise).
- **Behavior**: Upserts on `(company_id, currency_code, effective_date)`, writes `audit_logs` (`UPSERT_EXCHANGE_RATE`), and returns `200 OK` / `201 Created` with `ExchangeRateDto`.
