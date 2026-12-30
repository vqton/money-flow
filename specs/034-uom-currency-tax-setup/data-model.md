# Data Model: UOM Lifecycle, Currency Exchange Rates & Statutory Tax Reference

**Feature**: `034-uom-currency-tax-setup` | **Date**: 2026-12-30

## Database Tables

### 1. `uoms` (Existing)
- `id`: `BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY`
- `company_id`: `VARCHAR(20) NOT NULL`
- `code`: `VARCHAR(32) NOT NULL`
- `name`: `VARCHAR(120) NOT NULL`
- `is_active`: `BOOLEAN NOT NULL DEFAULT TRUE`

### 2. `exchange_rates` (`migrations/client/0027_exchange_rates.sql`)
- `id`: `BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY`
- `company_id`: `VARCHAR(20) NOT NULL`
- `currency_code`: `VARCHAR(8) NOT NULL CHECK (currency_code IN ('USD', 'EUR', 'JPY'))`
- `effective_date`: `DATE NOT NULL`
- `rate`: `NUMERIC(18,6) NOT NULL CHECK (rate > 0)`
- `created_by`: `BIGINT NOT NULL`
- `updated_at`: `TIMESTAMPTZ NOT NULL DEFAULT NOW()`
- `UNIQUE (company_id, currency_code, effective_date)`

## DTOs

- **`PatchUomRequest`**: `{ name?: String, is_active?: bool }` (at least one field required, non-empty `name` if provided).
- **`ExchangeRateDto`**: `{ id: i64, currency_code: String, effective_date: NaiveDate, rate: Decimal, updated_at: DateTime<Utc> }`
- **`UpsertExchangeRateRequest`**: `{ currency_code: String, effective_date: NaiveDate, rate: Decimal }`
