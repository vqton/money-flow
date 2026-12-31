# Research: Vietcombank Daily Exchange Rate Sync (`037-vcb-exchange-rate-sync`)

## 1. Upstream Vietcombank API & Decimal Parsing
- **Decision**: Fetch `https://www.vietcombank.com.vn/api/exchangerates?date=YYYY-MM-DD` on-demand from Actix via `reqwest` (`default-features = false, features = ["json", "rustls-tls"]`, 8s timeout) and parse `cash`/`transfer`/`sell` strings into `Option<Decimal>` (stripping `,` thousands separators and treating `"-"` / empty as `None`).
- **Rationale**: `rustls-tls` avoids OpenSSL native build issues on Windows and aligns with `sqlx`'s `tls-rustls`. Parsing upstream strings directly into `rust_decimal::Decimal` satisfies the zero-float invariant.
- **Alternatives considered**: Browser-direct `fetch` to VCB (rejected: blocked by CORS); Node.js crawler cron (rejected: breaks single-binary on-prem deployment and adds unnecessary background state).

## 2. Statutory Rate Basis & Precision (`AVERAGE`)
- **Decision**: Compute `AVERAGE` (`(transfer + sell) / 2` rounded to `0` decimal places via `Decimal::round_dp(0)`) on the backend (`VcbRateQuoteDto.average_rate`) as well as exposing `buy_cash`, `buy_transfer`, and `sell` strings so frontend UI never performs floating-point division.
- **Rationale**: Circular 99/2025/TT-BTC Art. 4 & Circular 200/133 use commercial bank transfer buy (`Mua CK`), sell (`Bán ra`), or average (`(CK + Bán)/2` for period-end revaluation `4131`). Returning precomputed exact `Decimal` strings from Rust eliminates any JS float math.

## 3. Offline / Unreachable Handling
- **Decision**: Map upstream network/timeout errors to a clean `ApiError::BadGateway` / `502` or `503` (or `422` for invalid date) with a clear Vietnamese-friendly message, never blocking manual `POST /api/v1/accounting/exchange-rates` in `CurrenciesTab.tsx`.
- **Rationale**: Preserves offline-first on-prem operation when the host has no internet access.
