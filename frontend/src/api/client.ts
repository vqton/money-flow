import type { components } from './schema';

export type ApiErrorBody = components['schemas']['ApiError'];

export class ApiClientError extends Error {
  status: number;
  code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

let expectedClientContext: string | null = null;

export function setExpectedClientContext(companyId: string | null): void {
  expectedClientContext = companyId;
}

function isClientPlanePath(path: string): boolean {
  return (
    path.startsWith('/api/v1/accounting/') ||
    path.startsWith('/api/v1/treasury/') ||
    path.startsWith('/api/v1/trading/') ||
    path.startsWith('/api/v1/reports/') ||
    path.startsWith('/api/v1/tax/') ||
    path.startsWith('/api/v1/construction/') ||
    path.startsWith('/api/v1/services/') ||
    path.startsWith('/api/v1/documents')
  );
}

export async function apiFetch<T>(path: string, init?: RequestInit): Promise<T> {
  const contextHeaders: Record<string, string> =
    expectedClientContext && isClientPlanePath(path)
      ? { 'X-Client-Context': expectedClientContext }
      : {};
  const res = await fetch(path, {
    ...init,
    credentials: 'include',
    headers: {
      'Content-Type': 'application/json',
      ...contextHeaders,
      ...(init?.headers ?? {}),
    },
  });

  if (!res.ok) {
    let code = 'HTTP_ERROR';
    let message = res.statusText;
    try {
      const body = (await res.json()) as ApiErrorBody;
      code = body.code ?? code;
      message = body.message ?? message;
    } catch {
      // ignore non-JSON error body
    }
    throw new ApiClientError(res.status, code, message);
  }

  if (res.status === 204) {
    return undefined as T;
  }
  return (await res.json()) as T;
}

export type AuthMe = components['schemas']['AuthMe'];

export type ClientCompany = components['schemas']['ClientCompany'];

export const authApi = {
  me: () => apiFetch<AuthMe>('/api/v1/auth/me'),
  login: (username: string, password: string) =>
    apiFetch<AuthMe>('/api/v1/auth/login', {
      method: 'POST',
      body: JSON.stringify({ username, password }),
    }),
  logout: () => apiFetch<void>('/api/v1/auth/logout', { method: 'POST' }),
};

export const firmApi = {
  listClients: () => apiFetch<ClientCompany[]>('/api/v1/firm/clients'),
  switchClient: (companyId: string) =>
    apiFetch<{ active_company_id: string }>(
      `/api/v1/firm/clients/${encodeURIComponent(companyId)}/switch`,
      { method: 'POST' },
    ),
  registerClient: (payload: components['schemas']['RegisterClientRequest']) =>
    apiFetch<ClientCompany>('/api/v1/firm/clients', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
};

export type PeriodDto = components['schemas']['Period'];
export type AccountDto = components['schemas']['Account'];
export type VoucherDto = components['schemas']['Voucher'];
export type CompanyConfigDto = components['schemas']['CompanyProfile'];
export type PartnerDto = components['schemas']['Partner'];
export type CreatePartnerRequest = components['schemas']['CreatePartnerRequest'];
export type TradingItemDto = components['schemas']['TradingItem'];
export type CreateItemRequest = components['schemas']['CreateItemRequest'];
export type WarehouseDto = components['schemas']['Warehouse'];
export type CreateWarehouseRequest = components['schemas']['CreateWarehouseRequest'];
export type PostVoucherRequest = components['schemas']['PostVoucherRequest'];
export type TrialBalanceRowDto = components['schemas']['TrialBalanceRow'];

export interface HealthCheckItemDto {
  code: string;
  name: string;
  status: 'PASS' | 'WARNING' | 'BLOCKED' | 'NOT_AVAILABLE';
  severity: 'BLOCKING' | 'WARNING' | 'INFORMATIONAL';
  message: string;
  affected_count: number;
  amount: string | null;
  action_path: string | null;
  source: string;
}

export interface PeriodHealthCheckDto {
  company_id: string;
  period_code: string;
  start_date: string;
  end_date: string;
  is_closed: boolean;
  closed_at: string | null;
  closed_by: number | null;
  overall_readiness: 'READY_TO_CLOSE' | 'BLOCKED' | 'CLOSED';
  blocking_count: number;
  warning_count: number;
  unavailable_count: number;
  checks: HealthCheckItemDto[];
  generated_at: string;
}

export const setupApi = {
  getConfig: () => apiFetch<CompanyConfigDto>('/api/v1/accounting/company'),
  listPeriods: () => apiFetch<PeriodDto[]>('/api/v1/accounting/periods'),
  getPeriodHealthCheck: (periodCode: string) =>
    apiFetch<PeriodHealthCheckDto>(
      `/api/v1/accounting/periods/${encodeURIComponent(periodCode)}/health-check`,
    ),
  postClosingEntries: (periodCode: string) =>
    apiFetch<{
      period_code: string;
      voucher: VoucherDto | null;
      net_profit: string;
      replayed: boolean;
    }>(
      `/api/v1/accounting/periods/${encodeURIComponent(periodCode)}/closing-entries`,
      { method: 'POST' },
    ),
  postVatNetting: (periodCode: string) =>
    apiFetch<{
      period_code: string;
      voucher: VoucherDto | null;
      netted_amount: string;
      replayed: boolean;
    }>(
      `/api/v1/accounting/periods/${encodeURIComponent(periodCode)}/vat-netting`,
      { method: 'POST' },
    ),
  reopenPeriod: (periodCode: string, reason: string) =>
    apiFetch<{
      period_code: string;
      is_closed: boolean;
      reversed_vouchers: number[];
    }>(
      `/api/v1/accounting/periods/${encodeURIComponent(periodCode)}/reopen`,
      { method: 'POST', body: JSON.stringify({ reason }) },
    ),
  closePeriod: (periodCode: string) =>
    apiFetch<{
      period_code: string;
      is_closed: boolean;
      closed_at?: string | null;
      closed_by?: number | null;
      health_check?: PeriodHealthCheckDto;
    }>(
      `/api/v1/accounting/periods/${encodeURIComponent(periodCode)}/close`,
      { method: 'POST' },
    ),
  closeFiscalYear: (year: string) =>
    apiFetch<{
      year: string;
      is_year_closed: boolean;
      transferred_4212_to_4211: string;
      voucher_id: number | null;
    }>(
      `/api/v1/accounting/fiscal-years/${encodeURIComponent(year)}/close`,
      { method: 'POST' },
    ),
  listAccounts: () => apiFetch<AccountDto[]>('/api/v1/accounting/accounts'),
  saveOpeningBalances: (rows: Array<{ code: string; debit: string; credit: string }>) =>
    apiFetch<void>('/api/v1/accounting/opening-balances', {
      method: 'POST',
      body: JSON.stringify({ rows }),
    }),
};

export const mdmApi = {
  listCustomers: () => apiFetch<PartnerDto[]>('/api/v1/treasury/customers'),
  createCustomer: (payload: CreatePartnerRequest) =>
    apiFetch<PartnerDto>('/api/v1/treasury/customers', { method: 'POST', body: JSON.stringify(payload) }),
  listSuppliers: () => apiFetch<PartnerDto[]>('/api/v1/treasury/suppliers'),
  createSupplier: (payload: CreatePartnerRequest) =>
    apiFetch<PartnerDto>('/api/v1/treasury/suppliers', { method: 'POST', body: JSON.stringify(payload) }),
  listItems: () => apiFetch<TradingItemDto[]>('/api/v1/trading/items'),
  createItem: (payload: CreateItemRequest) =>
    apiFetch<TradingItemDto>('/api/v1/trading/items', { method: 'POST', body: JSON.stringify(payload) }),
  listWarehouses: () => apiFetch<WarehouseDto[]>('/api/v1/trading/warehouses'),
  createWarehouse: (payload: CreateWarehouseRequest) =>
    apiFetch<WarehouseDto>('/api/v1/trading/warehouses', { method: 'POST', body: JSON.stringify(payload) }),
  listUoms: () =>
    apiFetch<Array<{ code: string; name: string; is_active: boolean }>>('/api/v1/accounting/uoms'),
  listBankAccounts: () => apiFetch<BankAccountDto[]>('/api/v1/treasury/bank-accounts'),
};

export interface BankAccountDto {
  id: number;
  account_number: string;
  bank_name: string;
  gl_account_code: string;
}

export const glApi = {
  listVouchers: () => apiFetch<VoucherDto[]>('/api/v1/accounting/vouchers'),
  createVoucher: (payload: PostVoucherRequest) =>
    apiFetch<VoucherDto>('/api/v1/accounting/vouchers', { method: 'POST', body: JSON.stringify(payload) }),
  voidVoucher: (id: number | string, reason: string) =>
    apiFetch<{ id: number; status: string }>(
      `/api/v1/accounting/vouchers/${encodeURIComponent(String(id))}/void`,
      { method: 'POST', body: JSON.stringify({ reason }) },
    ),
  trialBalance: (periodCode?: string) => {
    const query = periodCode ? `?period_code=${encodeURIComponent(periodCode)}` : '';
    return apiFetch<TrialBalanceRowDto[]>(`/api/v1/accounting/gl/trial-balance${query}`);
  },
};

export const cashApi = {
  list: () =>
    apiFetch<
      Array<{
        id: number;
        date: string;
        voucher_no: string;
        kind: string;
        partner: string;
        amount: string;
        status: 'POSTED' | 'REVERSED' | 'VOIDED';
      }>
    >('/api/v1/treasury/cash'),
  create: (payload: Record<string, unknown>) =>
    apiFetch<void>('/api/v1/accounting/cash', { method: 'POST', body: JSON.stringify(payload) }),
};

export interface TradingPurchasePayload {
  supplier_id: number;
  warehouse_id: number;
  item_id: number;
  posting_date: string;
  qty: string;
  unit_cost: string;
  freight_cost?: string;
  vat_rate?: string;
  description: string;
  idempotency_key: string;
}

export interface TradingPurchaseResult {
  voucher: VoucherDto;
  qty_on_hand?: string;
  total_value?: string;
  total_payable?: string;
  replayed: boolean;
}

export interface TradingSalePayload {
  customer_id: number;
  warehouse_id: number;
  item_id: number;
  posting_date: string;
  qty: string;
  unit_price: string;
  vat_rate?: string;
  description: string;
  idempotency_key: string;
}

export interface TradingSaleResult {
  voucher: VoucherDto;
  revenue?: string;
  vat_amount?: string;
  total_receivable?: string;
  cogs?: string;
  qty_on_hand?: string;
  total_value?: string;
  replayed: boolean;
}

export interface TradingReconciliationDto {
  inventory_subledger_value: string;
  inventory_gl_balance: string;
  difference: string;
  is_reconciled: boolean;
}

export interface AllocationInputDto {
  invoice_voucher_id: number;
  amount: string;
}

export interface OpenInvoiceDto {
  voucher_id: number;
  voucher_number: string;
  partner_id: number;
  posting_date: string;
  original_amount: string;
  allocated_amount: string;
  open_amount: string;
}

export interface PartnerAgingRowDto {
  partner_id: number;
  bucket_0_30: string;
  bucket_31_60: string;
  bucket_61_90: string;
  bucket_over_90: string;
  unapplied_credits: string;
  net_balance: string;
}

export interface ArApAgingResponseDto {
  partner_type: 'CUSTOMER' | 'SUPPLIER';
  as_of: string;
  total_net_balance: string;
  partners: PartnerAgingRowDto[];
}

export interface CustomerReceiptPayload {
  customer_id: number;
  posting_date: string;
  amount: string;
  cash_account_code?: string;
  bank_account_id?: number;
  description: string;
  idempotency_key: string;
  allocations?: AllocationInputDto[];
}

export interface SupplierPaymentPayload {
  supplier_id: number;
  posting_date: string;
  amount: string;
  cash_account_code?: string;
  bank_account_id?: number;
  description: string;
  idempotency_key: string;
  allocations?: AllocationInputDto[];
}

export interface TreasurySettlementResult {
  voucher: VoucherDto;
  customer_id?: number;
  supplier_id?: number;
  amount: string;
  replayed: boolean;
}

export const treasuryApi = {
  recordArReceipt: (payload: CustomerReceiptPayload) =>
    apiFetch<TreasurySettlementResult>('/api/v1/treasury/ar/receipts', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  recordApPayment: (payload: SupplierPaymentPayload) =>
    apiFetch<TreasurySettlementResult>('/api/v1/treasury/ap/payments', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  arApSummary: () => apiFetch<ArApSummaryDto>('/api/v1/treasury/ar-ap/summary'),
  listOpenInvoices: (partnerType: 'CUSTOMER' | 'SUPPLIER', partnerId?: number) => {
    const params = new URLSearchParams({ partner_type: partnerType });
    if (partnerId !== undefined) {
      params.set('partner_id', String(partnerId));
    }
    return apiFetch<OpenInvoiceDto[]>(`/api/v1/treasury/ar-ap/open-invoices?${params.toString()}`);
  },
  arApAging: (partnerType: 'CUSTOMER' | 'SUPPLIER', asOf: string) =>
    apiFetch<ArApAgingResponseDto>(
      `/api/v1/treasury/ar-ap/aging?partner_type=${encodeURIComponent(partnerType)}&as_of=${encodeURIComponent(asOf)}`,
    ),
};

export interface TradingPurchaseListItem {
  id: number;
  date: string;
  invoice_no: string;
  supplier_id: number;
  supplier: string;
  warehouse_id: number;
  warehouse: string;
  item_id: number;
  item_sku: string;
  qty: string;
  unit_cost: string;
  total: string;
  status: 'POSTED' | 'REVERSED' | 'VOIDED';
}

export interface TradingSaleListItem {
  id: number;
  date: string;
  invoice_no: string;
  customer: string;
  total: string;
  status: 'POSTED' | 'REVERSED' | 'VOIDED';
}

export interface ReturnableReceiptItem {
  movement_id: number;
  voucher_id: number;
  date: string;
  invoice_no: string;
  supplier_id: number;
  supplier: string;
  warehouse_id: number;
  warehouse: string;
  item_id: number;
  item_sku: string;
  original_qty: string;
  returned_qty: string;
  remaining_qty: string;
  unit_cost: string;
}

export interface PurchaseReturnPayload {
  supplier_id: number;
  warehouse_id: number;
  item_id: number;
  posting_date: string;
  qty: string;
  original_unit_cost: string;
  original_voucher_id?: number;
  original_movement_id?: number;
  description: string;
  idempotency_key: string;
}

export interface PurchaseReturnResult {
  voucher: VoucherDto;
  qty_on_hand?: string;
  total_value?: string;
  return_value?: string;
  replayed: boolean;
}

export interface WarehouseTransferPayload {
  from_warehouse_id: number;
  to_warehouse_id: number;
  item_id: number;
  movement_date: string;
  qty: string;
  idempotency_key?: string;
}

export interface WarehouseTransferResult {
  from_warehouse_id: number;
  to_warehouse_id: number;
  qty: string;
  transfer_value: string;
  gl_impact: boolean;
  replayed?: boolean;
}

export interface PurchaseInvoiceLinePayload {
  item_id: number;
  qty: string;
  unit_cost: string;
}

export interface PurchaseInvoicePayload {
  supplier_id: number;
  warehouse_id: number;
  posting_date: string;
  lines: PurchaseInvoiceLinePayload[];
  freight_cost?: string;
  vat_rate?: string;
  description: string;
  idempotency_key: string;
}

export interface PurchaseInvoiceResult {
  voucher: VoucherDto;
  total_inventory_value?: string;
  vat_amount?: string;
  total_payable?: string;
  freight_allocations?: string[];
  replayed: boolean;
}

export interface SalesReturnPayload {
  customer_id: number;
  warehouse_id: number;
  item_id: number;
  original_movement_id: number;
  posting_date: string;
  qty: string;
  unit_price: string;
  vat_rate?: string;
  description: string;
  idempotency_key: string;
}

export interface SalesReturnResult {
  voucher: VoucherDto;
  qty_on_hand?: string;
  total_value?: string;
  cogs_reversed?: string;
  replayed: boolean;
}

export interface InventoryMovementSummaryDto {
  id: number;
  movement_date: string;
  movement_type: string;
  voucher_id: number | null;
  voucher_number: string | null;
  warehouse_id: number;
  warehouse_name: string;
  item_id: number;
  item_sku: string;
  item_name: string;
  qty: string;
  unit_cost: string;
  total_value: string;
  status: string;
}

export const tradingApi = {
  listPurchases: () => apiFetch<TradingPurchaseListItem[]>('/api/v1/trading/purchases'),
  listReturnableReceipts: () =>
    apiFetch<ReturnableReceiptItem[]>('/api/v1/trading/purchase-returns/eligible'),
  createPurchase: (payload: TradingPurchasePayload) =>
    apiFetch<TradingPurchaseResult>('/api/v1/trading/purchases', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  postPurchaseInvoice: (payload: PurchaseInvoicePayload) =>
    apiFetch<PurchaseInvoiceResult>('/api/v1/trading/purchase-invoices', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  createPurchaseReturn: (payload: PurchaseReturnPayload) =>
    apiFetch<PurchaseReturnResult>('/api/v1/trading/purchase-returns', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  listSales: () => apiFetch<TradingSaleListItem[]>('/api/v1/trading/sales'),
  createSale: (payload: TradingSalePayload) =>
    apiFetch<TradingSaleResult>('/api/v1/trading/sales', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  postSalesReturn: (payload: SalesReturnPayload) =>
    apiFetch<SalesReturnResult>('/api/v1/trading/sales-returns', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  listMovements: () => apiFetch<InventoryMovementSummaryDto[]>('/api/v1/trading/movements'),
  createTransfer: (payload: WarehouseTransferPayload) =>
    apiFetch<WarehouseTransferResult>('/api/v1/trading/transfers', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  recalculateCost: (postingDate: string) =>
    apiFetch<{ period_code: string; run_no: number; total_cogs_delta: string; replayed: boolean }>(
      '/api/v1/trading/recalculate-cost',
      { method: 'POST', body: JSON.stringify({ posting_date: postingDate }) },
    ),
  reconciliation: () => apiFetch<TradingReconciliationDto>('/api/v1/trading/reconciliation'),
};

export const inventoryApi = {
  listMovements: () => apiFetch<InventoryMovementSummaryDto[]>('/api/v1/trading/movements'),
  createMovement: (payload: Record<string, unknown>) =>
    apiFetch<void>('/api/v1/accounting/inventory', { method: 'POST', body: JSON.stringify(payload) }),
  runValuation: (period: string) =>
    apiFetch<void>(`/api/v1/accounting/inventory/valuation?period=${encodeURIComponent(period)}`, { method: 'POST' }),
};

export type ArApReconciliationDto = components['schemas']['ArApReconciliation'];
export type ArApSummaryDto = components['schemas']['ArApSummary'];
export type PartnerBalanceDto = components['schemas']['PartnerBalance'];
export type VatSummaryDto = components['schemas']['VatSummary'];
export type IncomeStatementDto = components['schemas']['IncomeStatement'];
export type BalanceSheetDto = components['schemas']['BalanceSheet'];

export interface DashboardKpisDto {
  as_of: string;
  cash_and_bank: string;
  ar_total: string;
  ap_total: string;
  inventory_total: string;
}

export const reportingApi = {
  dashboardKpis: (asOf?: string) => {
    const target = asOf ?? new Date().toISOString().slice(0, 10);
    return apiFetch<DashboardKpisDto>(
      `/api/v1/reports/dashboard-kpis?as_of=${encodeURIComponent(target)}`,
    );
  },
  arApReconciliation: () =>
    apiFetch<ArApReconciliationDto>('/api/v1/treasury/ar-ap/reconciliation'),
  arApSummary: () =>
    apiFetch<ArApSummaryDto>('/api/v1/treasury/ar-ap/summary'),
  vatSummary: (periodCode: string) =>
    apiFetch<VatSummaryDto>(
      `/api/v1/tax/vat-summary?period_code=${encodeURIComponent(periodCode)}`,
    ),
  incomeStatement: (periodCode: string) =>
    apiFetch<IncomeStatementDto>(
      `/api/v1/reports/income-statement?period_code=${encodeURIComponent(periodCode)}`,
    ),
  balanceSheet: (asOf: string) =>
    apiFetch<BalanceSheetDto>(
      `/api/v1/reports/balance-sheet?as_of=${encodeURIComponent(asOf)}`,
    ),
};
