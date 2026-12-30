# API Contract: Service Sale Voucher (`Bán dịch vụ`)

**Feature**: `028-service-sale-voucher` | **Date**: 2026-12-30

## `POST /api/v1/trading/service-sales`

- **Auth**: Authenticated session cookie + `X-Client-Context` (`ActiveClient::resolve`).

### Request JSON
```json
{
  "customer_id": 8,
  "posting_date": "2026-12-30",
  "payment_mode": "CREDIT",
  "due_date": "2027-01-15",
  "description": "Cung cấp dịch vụ tư vấn T12/2026",
  "idempotency_key": "ss-1735540000-xyz",
  "invoice_serial": "1C26TAA",
  "invoice_no": "0000045",
  "invoice_date": "2026-12-30",
  "partner_tax_code": "0101234567",
  "lines": [
    {
      "description": "Tư vấn triển khai ERP",
      "credit_account_code": "5113",
      "amount": "20000000",
      "vat_rate": "10",
      "vat_account_code": "3331"
    }
  ]
}
```

### Responses
- **`201 Created`**: New voucher posted (`ar_open_amount = grand_total` for `CREDIT`, `"0"` for `CASH`/`BANK`).
- **`200 OK`**: Idempotent replay (`replayed: true`, even if period is now closed).
- **`401 Unauthorized`**, **`404 Not Found`** (missing customer), **`409 Conflict`**, **`422 Unprocessable Entity`** (`PERIOD_CLOSED`, `DETAIL_ACCOUNT_REQUIRED`, invalid account prefix/amount/vat_rate).
