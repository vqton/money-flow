# Implementation Plan: Vietcombank Daily Exchange Rate Sync (`037-vcb-exchange-rate-sync`)

**Branch**: `037-vcb-exchange-rate-sync` | **Date**: 2026-12-31 | **Spec**: [spec.md](file:///d:/money-flow/specs/037-vcb-exchange-rate-sync/spec.md)

## Summary
1. **Backend (`Cargo.toml` + `src/accounting_core/vcb_fx.rs` + `src/lib.rs`)**:
   - Add `reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }`.
   - Implement `parse_vcb_payload` (pure function + unit tests for comma stripping, `"-"` -> `None`, `average_rate` rounding) and `GET /api/v1/accounting/exchange-rates/vcb?date=YYYY-MM-DD` (requires `AuthenticatedUser`, 8s timeout, maps upstream errors cleanly).
   - Register route in `src/lib.rs`.
2. **Frontend (`frontend/src/api/client.ts` + `CurrenciesTab.tsx` + `CurrenciesTab.test.tsx`)**:
   - Add `VcbRateQuoteDto`, `VcbExchangeRatesResponseDto`, and `mdmApi.fetchVcbRates(date)` in `frontend/src/api/client.ts`.
   - Add `"Lấy tỷ giá VCB"` button & Modal (`destroyOnHidden`) in `CurrenciesTab.tsx`: date picker, fetch button, rate basis selector (`TRANSFER` / `SELL` / `AVERAGE`), currency multi-select/checkboxes, and batch save via `mdmApi.upsertExchangeRate`.
   - Add Vitest tests for VCB quote parsing/UI states in `CurrenciesTab.test.tsx`.

## Technical Context
- **Language/Version**: Rust 2024 (`actix-web 4`, `reqwest 0.12`, `rust_decimal`), TypeScript / React 19 / Ant Design 5 / Vitest.
- **Database Changes**: None (reuses `exchange_rates` table from `0015_master_data_and_einvoice.sql`).
- **Constitution Check**: Zero-float `Decimal`, server-derived auth (`AuthenticatedUser` + `ActiveClient::resolve`), offline-safe fallback, `<500` lines/file.

## Project Structure
```text
Cargo.toml                                            # reqwest 0.12 (json, rustls-tls)
src/accounting_core/mod.rs                            # pub mod vcb_fx;
src/accounting_core/vcb_fx.rs                         # VCB API client, pure parser, GET handler + unit tests
src/lib.rs                                            # register fetch_vcb_exchange_rates
frontend/src/api/client.ts                            # VcbRateQuoteDto & mdmApi.fetchVcbRates
frontend/src/pages/setup/CurrenciesTab.tsx            # "Lấy tỷ giá VCB" button + VCB Sync Modal
frontend/src/pages/setup/CurrenciesTab.test.tsx       # Vitest tests
```
