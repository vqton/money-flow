# Feature Specification: Vietcombank Daily Exchange Rate Sync

**Feature Branch**: `037-vcb-exchange-rate-sync`  
**Created**: 2026-12-31  
**Status**: Draft  
**Input**: User description: "Integrate Vietcombank open exchange rate API (inspired by exchange-rate-vcb-crawl) into the Currency & Exchange Rates workspace so accountants can fetch daily official rates (Buy Cash, Buy Transfer, Sell) for a chosen date, select which rate type/currencies to apply, and save them with full auditability and offline-first fallback."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Fetch Official Vietcombank Rates for a Date (Priority: P1)

As an accountant recording foreign currency transactions or preparing period-end FX revaluation (`4131`), I want to click "Lấy tỷ giá VCB" for a selected date to fetch official Vietcombank rates (Cash Buy, Transfer Buy, Sell) for supported currencies (`USD`, `EUR`, `JPY`, etc.) instead of looking them up manually.

**Why this priority**: Eliminates manual lookup and typing errors for daily/period-end accounting exchange rates.

**Independent Test**: Can be tested independently by requesting VCB rates for a valid date (`YYYY-MM-DD`), verifying parsed `Buy`, `Transfer`, and `Sell` decimal values return cleanly, and verifying graceful error handling when the external service is unreachable or the date is invalid.

**Acceptance Scenarios**:

1. **Given** an authenticated accountant in the Currency & Exchange Rates tab, **When** they open the VCB sync modal, choose a date, and click "Tải tỷ giá VCB", **Then** the system displays the official Vietcombank rates (`Mua tiền mặt`, `Mua chuyển khoản`, `Bán ra`) for matching currencies (`USD`, `EUR`, `JPY`, etc.).
2. **Given** an offline environment or unreachable VCB endpoint, **When** the accountant attempts to fetch VCB rates, **Then** the system displays a non-blocking warning message and leaves manual rate entry fully functional.

---

### User Story 2 - Select Rate Basis & Save Rates to Client Ledger (Priority: P1)

As an accountant applying statutory exchange rate rules (Circular 99/2025/TT-BTC Art. 4 & Circular 133/2016/TT-BTC), I want to choose the statutory rate basis (`Mua chuyển khoản`, `Bán ra`, or `Bình quân mua/bán`) and save selected currencies into the client's daily exchange rate table.

**Why this priority**: Different accounting events require different commercial bank rate bases (transfer buy for receivables/inflows, sell for payables/outflows, average for revaluation).

**Independent Test**: Can be tested independently by selecting a rate basis (`TRANSFER` / `SELL` / `AVERAGE`) on fetched VCB rows, confirming the computed target rate uses exact decimal arithmetic, and saving them to the client's exchange rate history.

**Acceptance Scenarios**:

1. **Given** fetched VCB rates for `2026-12-30` (`Transfer = 25,200`, `Sell = 25,500`), **When** the accountant chooses `Bình quân mua/bán (CK & Bán)`, **Then** the previewed rate is `25,350` using exact decimal rounding and saves to the daily exchange rate history.
2. **Given** an already-saved rate for the same currency and date, **When** the accountant saves an updated VCB rate for that date, **Then** the existing rate for that date is cleanly updated without creating duplicate date rows.

---

### Edge Cases

- What happens when Vietcombank returns `"-"` or empty string for a currency's Cash Buy or Transfer rate? That rate field is treated as unavailable (`null`) and excluded from average calculation unless both Transfer and Sell are positive.
- What happens when the user selects a future date or a weekend/holiday with no published VCB table? The system displays a clear notice that no VCB rate table was found for that date and allows picking another date or entering the rate manually.
- What happens when the user switches client companies while the VCB sync modal is open? All modal state and client exchange rate tables reset cleanly to the active client.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST provide an authenticated backend endpoint to fetch and parse Vietcombank exchange rates for a specified `date` (`YYYY-MM-DD`) into exact decimal strings without binary floating-point conversion.
- **FR-002**: The backend VCB parser MUST normalize Vietcombank's numeric formatting (comma thousands separators, `"-"` placeholders) and filter/expose standard currencies (`USD`, `EUR`, `JPY`, etc.) with `buy_cash`, `buy_transfer`, and `sell` rates.
- **FR-003**: The Currency & Exchange Rates UI MUST provide a "Lấy tỷ giá VCB" workflow allowing the accountant to pick a date, fetch VCB rates, choose a statutory rate basis (`Mua chuyển khoản`, `Bán ra`, or `Bình quân CK/Bán`), select currencies, and save them into the client's exchange rate history.
- **FR-004**: When the VCB external API is unavailable (offline/timeout/upstream error), the system MUST return a clear, non-blocking error message without crashing or breaking manual exchange rate entry.

### Key Entities

- **VCB Exchange Rate Quote (`Tỷ giá tham chiếu VCB`)**: Transient quote fetched for a date containing `currency_code`, `currency_name`, `buy_cash`, `buy_transfer`, and `sell` decimal values.
- **Client Daily Exchange Rate (`Tỷ giá quy đổi theo ngày`)**: Existing persisted client-scoped exchange rate keyed by `(company_id, currency_code, rate_date)`.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Accountants can fetch and save daily VCB rates for all active foreign currencies in under 5 seconds (fewer than 3 clicks).
- **SC-002**: 100% of parsed and averaged VCB rates preserve exact decimal precision with zero floating-point rounding drift.
- **SC-003**: 100% of manual exchange rate workflows remain operational when the host has no internet access.

## Assumptions

- Only Vietcombank's public exchange rate API (`https://www.vietcombank.com.vn/api/exchangerates?date=YYYY-MM-DD`) is targeted in this phase; other banks (BIDV, VietinBank) are out of scope.
- VCB quotes are fetched on-demand by user action (no background cron daemon required).
