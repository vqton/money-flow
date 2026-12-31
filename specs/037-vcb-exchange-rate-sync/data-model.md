# Data Model: Vietcombank Daily Exchange Rate Sync (`037-vcb-exchange-rate-sync`)

No database migrations required; reuses `exchange_rates` (`company_id, currency_code, rate_date, rate NUMERIC(18,4)`).

## Backend DTOs (`src/accounting_core/vcb_fx.rs`)

### `VcbRateQuoteDto`
| Field | Type | Validation / Notes |
|---|---|---|
| `currency_code` | `String` | Uppercase ISO code (`USD`, `EUR`, `JPY`, ...) |
| `currency_name` | `String` | Display name from VCB |
| `buy_cash` | `Option<Decimal>` | `> 0` if published, `None` when `"-"` |
| `buy_transfer` | `Option<Decimal>` | `> 0` if published, `None` when `"-"` |
| `sell` | `Option<Decimal>` | `> 0` if published, `None` when `"-"` |
| `average_rate` | `Option<Decimal>` | `(buy_transfer + sell) / 2` rounded `round_dp(0)` when both present |

### `VcbExchangeRatesResponseDto`
| Field | Type | Notes |
|---|---|---|
| `date` | `NaiveDate` | Requested `YYYY-MM-DD` date |
| `source` | `String` | `"VIETCOMBANK"` |
| `rates` | `Vec<VcbRateQuoteDto>` | Parsed currency rows ordered by `currency_code ASC` |
