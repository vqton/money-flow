# API Contract: Service Purchase Voucher (`Mua dịch vụ`)

**Feature**: `027-service-purchase-voucher` | **Date**: 2026-12-30

## `POST /api/v1/trading/service-purchases`

- **Auth**: Authenticated session cookie + `X-Client-Context` (`ActiveClient::resolve`).
- **Role**: Operator / Chief Accountant / Admin (standard posting role).

### Request JSON
```json
{
  "supplier_id": 12,
  "posting_date": "2026-12-30",
  "payment_mode": "CREDIT",
  "cash_account_code": null,
  "due_date": "2027-01-15",
  "description": "Thuê văn phòng & Internet tháng 12/2026",
  "idempotency_key": "sp-1735539000-abc123",
  "invoice_serial": "1C26TAA",
  "invoice_no": "0000456",
  "invoice_date": "2026-12-30",
  "partner_tax_code": "0101234567",
  "lines": [
    {
      "description": "Phí thuê văn phòng T12",
      "debit_account_code": "6422",
      "amount": "15000000",
      "vat_rate": "10",
      "vat_amount": "1500000",
      "vat_account_code": "1331"
    }
  ]
}
```

### Responses
- **`201 Created`**: New voucher posted.
```json
{
  "voucher": {
    "id": 105,
    "voucher_number": "CT-2026-0105",
    "posting_date": "2026-12-30",
    "period_code": "2026-12",
    "description": "Thuê văn phòng & Internet tháng 12/2026",
    "status": "POSTED",
    "total_amount": "16500000"
  },
  "payment_mode": "CREDIT",
  "subtotal": "15000000",
  "vat_total": "1500000",
  "grand_total": "16500000",
  "ap_open_amount": "16500000",
  "replayed": false
}
```
- **`200 OK`**: Idempotent replay (`replayed: true`) when `idempotency_key` matches an existing voucher with identical payload (even if period is now closed).
- **`401 Unauthorized`**: Unauthenticated request.
- **`404 Not Found`**: `supplier_id` does not exist for active company.
- **`409 Conflict`**: `idempotency_key` reused with different payload, or `X-Client-Context` mismatch.
- **`422 Unprocessable Entity`**:
  - `PERIOD_CLOSED`
  - `DETAIL_ACCOUNT_REQUIRED` / invalid account code
  - Empty `lines`, non-positive `amount`, invalid `vat_rate`, or empty `description`/`idempotency_key`

## Existing Reused Endpoints
- `POST /api/v1/trading/einvoice/parse` (`invoice_type: "INPUT"`) — XML HĐĐT parsing & supplier MST matching.
- `GET /api/v1/treasury/ap/open-invoices` & `GET /api/v1/treasury/ar-ap/aging` — displays unpaid `CREDIT` service purchases automatically via `ar_ap_ledger`.
- `POST /api/v1/treasury/ap/payments` — settles unpaid `CREDIT` service purchases.
- `POST /api/v1/accounting/vouchers/{id}/void` — reverses unallocated service purchases (`FULL_REVERSAL`).
