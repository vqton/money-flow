# UI & Component Contract: AR Hub & FIFO Receipt Clearing

**Feature**: `031-ar-misa-fast-ux` | **Date**: 2026-12-30

## 1. Consumed Backend Endpoints (Unchanged)

| Operation | Method & Path | Query / Body | Notes |
|---|---|---|---|
| Summary & GL Reconciliation | `GET /api/v1/reporting/ar-ap/summary` | — | Returns `ar[]`, `ap[]`, `ar_reconciled`, `ap_reconciled` |
| Aging Buckets | `GET /api/v1/treasury/ar-ap/aging` | `partner_type=CUSTOMER\|SUPPLIER`, `as_of=YYYY-MM-DD` | Returns `partners[]` + `total_net_balance` |
| Open Invoices | `GET /api/v1/treasury/ar-ap/open-invoices` | `partner_type=CUSTOMER`, `partner_id?` | Optional `partner_id` returns all open customer invoices |
| Customer Master | `GET /api/v1/mdm/customers` | — | Used to resolve `code`, `name`, `tax_code` |
| Post Receipt + Clearing | `POST /api/v1/treasury/customer-receipts` | `CustomerReceiptPayload` (`allocations[]`) | Atomic GL + `ar_ap_allocations` + FX `515`/`635` |

## 2. Component Contracts

### `ArApSummaryPage` (`frontend/src/pages/reporting/ArApSummaryPage.tsx`)
- **Props**:
  ```ts
  export interface ArApSummaryPageProps {
    onCollectPayment?: (draft: ArReceiptDraft) => void;
  }
  ```
- **Guaranteed UI States**:
  - Loading: `<Table loading />` on active tab.
  - Error: `<Alert type="error" />` (no hardcoded fallback).
  - Empty: Vietnamese `emptyText` per tab.
  - Toolbar: `flexWrap: 'wrap'`, `Ngày chốt` date input, search input (`Mã / Tên KH / MST`), `Xuất Excel` button.

### `CustomerArDrawer` (`frontend/src/pages/reporting/CustomerArDrawer.tsx`)
- **Props**:
  ```ts
  export interface CustomerArDrawerProps {
    open: boolean;
    customer: CustomerArRow | null;
    agingRow: PartnerAgingRowDto | null;
    asOf: string;
    onClose: () => void;
    onCollectPayment: (draft: ArReceiptDraft) => void;
  }
  ```
- Fetches `treasuryApi.listOpenInvoices('CUSTOMER', customer.partnerId)` when `open && customer !== null`.

### `CashBankFormPage` (`frontend/src/pages/cash/CashBankFormPage.tsx`)
- **Props**:
  ```ts
  export interface CashBankFormPageProps {
    periods?: PeriodDto[];
    initialDraft?: ArReceiptDraft | null;
    onCancel: () => void;
    onSaved: () => void;
  }
  ```
- **New Pure Helper**:
  - `computeFifoAllocations(receiptAmountRaw: string, openInvoices: OpenInvoiceDto[], currencyCode: string): Record<number, string>`
  - Allocates in `openInvoices` order (`posting_date ASC`) using `BigInt` (`parseDecimalScaled` / `formatScaledDecimal`).
