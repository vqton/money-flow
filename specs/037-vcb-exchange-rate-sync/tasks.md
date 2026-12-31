---

description: "Task list for Vietcombank Daily Exchange Rate Sync (037-vcb-exchange-rate-sync)"
---

# Tasks: Vietcombank Daily Exchange Rate Sync

**Input**: Design documents from `/specs/037-vcb-exchange-rate-sync/`  
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/vcb-fx-api.md`, `quickstart.md`

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Backend VCB Proxy & Decimal Parser (`US1` + `US2`)

- [X] T001 Add `reqwest` (`default-features = false`, `features = ["json", "rustls-tls"]`) to `Cargo.toml`
- [X] T002 [P] [US1] [US2] Implement `VcbRateQuoteDto`, `VcbExchangeRatesResponseDto` (`VcbRateQuoteDto.buy_cash`, `VcbRateQuoteDto.buy_transfer`, `VcbRateQuoteDto.sell`, `VcbRateQuoteDto.average_rate` per `data-model.md`), `parse_vcb_payload`, `GET /api/v1/accounting/exchange-rates/vcb`, and unit tests in `src/accounting_core/vcb_fx.rs`
- [X] T003 [US1] Export `pub mod vcb_fx;` in `src/accounting_core/mod.rs` and register `accounting_core::vcb_fx::fetch_vcb_exchange_rates` in `src/lib.rs`

---

## Phase 2: Frontend API Client & VCB Sync Modal (`US1` + `US2`)

- [X] T004 [P] [US1] Add `VcbRateQuoteDto`, `VcbExchangeRatesResponseDto`, and `mdmApi.fetchVcbRates` in `frontend/src/api/client.ts`
- [X] T005 [US1] [US2] Add `"Lấy tỷ giá VCB"` button, VCB sync modal (`destroyOnHidden`, date picker, rate basis selector `TRANSFER` / `SELL` / `AVERAGE`, currency checkboxes, non-blocking error `Alert`, and batch save via `mdmApi.upsertExchangeRate`) in `frontend/src/pages/setup/CurrenciesTab.tsx`
- [X] T006 [P] [US1] [US2] Add Vitest DOM tests covering `"Lấy tỷ giá VCB"` trigger, currency config, and error `Alert`s in `frontend/src/pages/setup/CurrenciesTab.test.tsx`

---

## Phase 3: Verification, Review & Sync Gate

- [X] T007 Run backend gate (`cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test`)
- [X] T008 Run frontend gate (`cd d:\money-flow\frontend && npm test && npm run build`), `codegraph sync`, and mark `tasks.md` `[X]`
