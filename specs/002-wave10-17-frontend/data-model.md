# Data Model (Frontend DTOs): Wave 10.17

All monetary and quantity fields are `string` (`NUMERIC(18,4)`), never JS `number`.

- **DashboardKpisDto**: `{ cash_and_bank: string; ar_total: string; ap_total: string; inventory_total: string; as_of: string }`
- **PurchaseInvoiceRequest**: `{ supplier_id: number; warehouse_id: number; posting_date: string; lines: Array<{ item_id: number; qty: string; unit_cost: string }>; freight_cost?: string | null; vat_rate?: string | null; description: string; idempotency_key: string }`
- **SalesReturnRequest**: `{ customer_id: number; warehouse_id: number; item_id: number; original_movement_id: number; posting_date: string; qty: string; unit_price: string; vat_rate?: string | null; description: string; idempotency_key: string }`
- **InventoryMovementSummaryDto**: `{ id: number; movement_date: string; movement_type: string; voucher_id: number | null; voucher_number: string | null; warehouse_id: number; warehouse_name: string; item_id: number; item_sku: string; item_name: string; qty: string; unit_cost: string; total_value: string; status: string }`
- **OpenInvoiceDto**: `{ voucher_id: number; voucher_number: string; partner_id: number; posting_date: string; original_amount: string; allocated_amount: string; open_amount: string }`
- **ArApAgingResponseDto**: `{ partner_type: 'CUSTOMER' | 'SUPPLIER'; as_of: string; total_net_balance: string; partners: PartnerAgingRowDto[] }`
- **CustomerReceiptRequest / SupplierPaymentRequest**: add `bank_account_id?: number | null` and `allocations?: Array<{ invoice_voucher_id: number; amount: string }> | null`.
