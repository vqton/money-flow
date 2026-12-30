# Research: UOM Lifecycle, Currency Exchange Rates & Statutory Tax Reference

**Feature**: `034-uom-currency-tax-setup` | **Date**: 2026-12-30

## 1. Existing `uoms` Schema & Non-Destructive Lifecycle

- **Finding**: `uoms` table already exists (`id, company_id, code, name, is_active`) with `GET /api/v1/accounting/uoms` and `POST /api/v1/accounting/uoms` in `src/treasury/master_data.rs`.
- **Decision**: Add `PATCH /api/v1/accounting/uoms/{id}` accepting `{ name?, is_active? }`, updating `WHERE company_id = $1 AND id = $2`, and writing `UPDATE_UOM` to `audit_logs`. Never expose `DELETE`.
- **Rationale**: Prevents foreign-key/reference breakage on historical `items` and `voucher_lines` while letting accountants hide obsolete UOMs.

## 2. Exchange Rates Storage & Upsert

- **Decision**: Add `exchange_rates (id, company_id, currency_code, effective_date, rate NUMERIC(18,6) CHECK (rate > 0), created_by, updated_at, UNIQUE (company_id, currency_code, effective_date))` in `0027_exchange_rates.sql`.
- **Rationale**: Upserting on `(company_id, currency_code, effective_date)` ensures deterministic rate resolution per day and rejects `rate <= 0` or unsupported currencies (`USD`, `EUR`, `JPY`) with `422`.

## 3. Statutory Tax Reference Placement

- **Decision**: Keep statutory VAT rates (`KCT`, `0%`, `5%`, `8%`, `10%`) and PIT brackets read-only inside `CompanySetupPage` (`Biểu thuế GTGT & TNCN` tab), while keeping editable effective-dated parameters (`VAT_REDUCED_RATE`, `PIT_PERSONAL_DEDUCTION`, `CIT_RATE`) in `FirmSettingsPage` (`ADMIN` only).
- **Rationale**: Enforces `GEMINI.md` Layer 1 vs Layer 3 separation.
