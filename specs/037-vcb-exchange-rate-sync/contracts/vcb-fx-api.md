# API Contracts: Vietcombank Daily Exchange Rate Sync (`037-vcb-exchange-rate-sync`)

## `GET /api/v1/accounting/exchange-rates/vcb?date=YYYY-MM-DD`
- **Auth**: Requires `AuthenticatedUser` + active client (`401 Unauthorized` if unauthenticated).
- **Query**: `date` (`NaiveDate`, `YYYY-MM-DD`, defaults to today if omitted? Required or defaults cleanly to `Utc::now().date_naive()`).
- **Responses**:
  - `200 OK`: `VcbExchangeRatesResponseDto`:
    ```json
    {
      "date": "2026-12-30",
      "source": "VIETCOMBANK",
      "rates": [
        {
          "currency_code": "USD",
          "currency_name": "US DOLLAR",
          "buy_cash": "25170.0000",
          "buy_transfer": "25200.0000",
          "sell": "25500.0000",
          "average_rate": "25350"
        }
      ]
    }
    ```
  - `422 Unprocessable Entity`: invalid `date` format.
  - `502 Bad Gateway` / `503 Service Unavailable` (mapped via `ApiError`): upstream VCB unreachable/offline or non-200 response.
