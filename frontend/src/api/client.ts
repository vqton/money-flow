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
    path.startsWith('/api/v1/assets/') ||
    path.startsWith('/api/v1/payroll/') ||
    path.startsWith('/api/v1/mdm/') ||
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

export async function downloadClientXml(path: string, fallbackFilename: string): Promise<void> {
  const contextHeaders: Record<string, string> =
    expectedClientContext && isClientPlanePath(path)
      ? { 'X-Client-Context': expectedClientContext }
      : {};
  const res = await fetch(path, {
    credentials: 'include',
    headers: contextHeaders,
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
  const blob = await res.blob();
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = fallbackFilename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

export type ProviderRole = 'ADMIN' | 'CHIEF_ACCOUNTANT' | 'ACCOUNTANT';

export type AuthMe = components['schemas']['AuthMe'] & {
  role?: ProviderRole;
  is_system_admin?: boolean;
};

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
export interface AccountDto {
  account_code: string;
  name_vi: string;
  name_en: string;
  normal_balance: 'DEBIT' | 'CREDIT' | 'BOTH' | string;
  parent_code: string | null;
  account_level: number;
  is_detail: boolean;
  is_debt_account: boolean;
  is_fx_tracked: boolean;
  is_system: boolean;
  is_active: boolean;
}

export interface UpsertAccountRequest {
  account_code: string;
  name_vi: string;
  name_en?: string;
  normal_balance: 'DEBIT' | 'CREDIT' | 'BOTH';
  parent_code?: string | null;
  is_debt_account?: boolean;
  is_fx_tracked?: boolean;
}

export interface PatchAccountRequest {
  name_vi?: string;
  name_en?: string;
  is_debt_account?: boolean;
  is_fx_tracked?: boolean;
  is_active?: boolean;
}

export interface OpeningBalanceRowInput {
  code: string;
  debit: string;
  credit: string;
}

export interface OpeningArApItemInput {
  partner_type: 'CUSTOMER' | 'SUPPLIER';
  partner_id: number;
  account_code: string;
  reference_no: string;
  currency_code: string;
  exchange_rate: string;
  foreign_amount: string | null;
  debit: string;
  credit: string;
}

export interface OpeningInventoryItemInput {
  warehouse_id: number;
  item_id: number;
  account_code: string;
  qty_on_hand: string;
  total_value: string;
}

export interface OpeningBalancesRequest {
  posting_date?: string | null;
  idempotency_key?: string | null;
  rows: OpeningBalanceRowInput[];
  ar_ap_items: OpeningArApItemInput[];
  inventory_items: OpeningInventoryItemInput[];
}

export interface OpeningBalancesSnapshotDto {
  voucher_id: number | null;
  posting_date: string | null;
  rows: OpeningBalanceRowInput[];
  ar_ap_items: OpeningArApItemInput[];
  inventory_items: OpeningInventoryItemInput[];
}

export interface OpeningBalancesPostResponse {
  voucher_id: number;
  voucher_number: string;
  posting_date: string;
  replayed: boolean;
}
export interface VoucherDetailLineDto {
  line_no: number;
  account_code: string;
  account_name: string;
  debit: string;
  credit: string;
}

export interface VoucherDetailDto {
  id: number;
  voucher_number: string;
  posting_date: string;
  period_code: string;
  description: string;
  status: string;
  correction_type: string | null;
  reversal_of_voucher_id: number | null;
  invoice_serial: string | null;
  invoice_no: string | null;
  invoice_date: string | null;
  partner_tax_code: string | null;
  total_amount: string;
  lines: VoucherDetailLineDto[];
}

export type VoucherDto = components['schemas']['Voucher'];
export type CompanyConfigDto = components['schemas']['CompanyProfile'];
export type PartnerDto = components['schemas']['Partner'] & {
  short_name?: string | null;
  province?: string | null;
  ward_street?: string | null;
  partner_group?: string | null;
  payment_term_days?: number;
  credit_limit?: string;
  bank_account?: string | null;
  bank_name?: string | null;
  bank_branch?: string | null;
  contact_name?: string | null;
  contact_title?: string | null;
  phone?: string | null;
  email?: string | null;
  notes?: string | null;
};
export type CreatePartnerRequest = components['schemas']['CreatePartnerRequest'] & {
  short_name?: string | null;
  province?: string | null;
  ward_street?: string | null;
  partner_group?: string | null;
  payment_term_days?: number;
  credit_limit?: string;
  bank_account?: string | null;
  bank_name?: string | null;
  bank_branch?: string | null;
  contact_name?: string | null;
  contact_title?: string | null;
  phone?: string | null;
  email?: string | null;
  notes?: string | null;
};
export type UpdatePartnerRequest = CreatePartnerRequest;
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
  upsertAccount: (payload: UpsertAccountRequest) =>
    apiFetch<AccountDto>('/api/v1/accounting/accounts', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  patchAccount: (accountCode: string, payload: PatchAccountRequest) =>
    apiFetch<AccountDto>(`/api/v1/accounting/accounts/${encodeURIComponent(accountCode)}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    }),
  deleteAccount: (accountCode: string) =>
    apiFetch<{ deleted: string }>(`/api/v1/accounting/accounts/${encodeURIComponent(accountCode)}`, {
      method: 'DELETE',
    }),
  seedAccounts: () =>
    apiFetch<{ regime_code: string; seeded: number }>('/api/v1/accounting/accounts/seed', {
      method: 'POST',
    }),
  getOpeningBalances: () =>
    apiFetch<OpeningBalancesSnapshotDto>('/api/v1/accounting/opening-balances'),
  saveOpeningBalances: (payload: OpeningBalancesRequest) =>
    apiFetch<OpeningBalancesPostResponse>('/api/v1/accounting/opening-balances', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
};

export interface VcbRateQuoteDto {
  currency_code: string;
  currency_name: string;
  buy_cash: string | null;
  buy_transfer: string | null;
  sell: string | null;
  average_rate: string | null;
}

export interface VcbExchangeRatesResponseDto {
  date: string;
  source: string;
  rates: VcbRateQuoteDto[];
}

export const mdmApi = {
  listCustomers: () => apiFetch<PartnerDto[]>('/api/v1/treasury/customers'),
  createCustomer: (payload: CreatePartnerRequest) =>
    apiFetch<PartnerDto>('/api/v1/treasury/customers', { method: 'POST', body: JSON.stringify(payload) }),
  updateCustomer: (id: number, payload: UpdatePartnerRequest) =>
    apiFetch<PartnerDto>(`/api/v1/treasury/customers/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    }),
  listSuppliers: () => apiFetch<PartnerDto[]>('/api/v1/treasury/suppliers'),
  createSupplier: (payload: CreatePartnerRequest) =>
    apiFetch<PartnerDto>('/api/v1/treasury/suppliers', { method: 'POST', body: JSON.stringify(payload) }),
  updateSupplier: (id: number, payload: UpdatePartnerRequest) =>
    apiFetch<PartnerDto>(`/api/v1/treasury/suppliers/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    }),
  listItems: () => apiFetch<TradingItemDto[]>('/api/v1/trading/items'),
  createItem: (payload: CreateItemRequest) =>
    apiFetch<TradingItemDto>('/api/v1/trading/items', { method: 'POST', body: JSON.stringify(payload) }),
  listWarehouses: () => apiFetch<WarehouseDto[]>('/api/v1/trading/warehouses'),
  createWarehouse: (payload: CreateWarehouseRequest) =>
    apiFetch<WarehouseDto>('/api/v1/trading/warehouses', { method: 'POST', body: JSON.stringify(payload) }),
  listUoms: () => apiFetch<UomDto[]>('/api/v1/accounting/uoms'),
  createUom: (payload: { code: string; name: string }) =>
    apiFetch<UomDto>('/api/v1/accounting/uoms', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateUom: (id: number, payload: { name?: string; is_active?: boolean }) =>
    apiFetch<UomDto>(`/api/v1/accounting/uoms/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    }),
  listExchangeRates: (currencyCode?: string) => {
    const qs = currencyCode ? `?currency_code=${encodeURIComponent(currencyCode)}` : '';
    return apiFetch<ExchangeRateDto[]>(`/api/v1/accounting/exchange-rates${qs}`);
  },
  upsertExchangeRate: (payload: UpsertExchangeRateRequest) =>
    apiFetch<ExchangeRateDto>('/api/v1/accounting/exchange-rates', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  fetchVcbRates: (date?: string) => {
    const qs = date ? `?date=${encodeURIComponent(date)}` : '';
    return apiFetch<VcbExchangeRatesResponseDto>(`/api/v1/accounting/exchange-rates/vcb${qs}`);
  },
  listBankAccounts: () => apiFetch<BankAccountDto[]>('/api/v1/treasury/bank-accounts'),
};

export interface UomDto {
  id: number;
  code: string;
  name: string;
  is_active: boolean;
}

export interface ExchangeRateDto {
  id: number;
  currency_code: string;
  rate_date: string;
  rate: string;
}

export interface UpsertExchangeRateRequest {
  currency_code: string;
  rate_date: string;
  rate: string;
}

export interface BankAccountDto {
  id: number;
  account_number: string;
  bank_name: string;
  gl_account_code: string;
}

export const glApi = {
  listVouchers: () => apiFetch<VoucherDto[]>('/api/v1/accounting/vouchers'),
  listVouchersPage: async (
    limit = 50,
    offset = 0,
  ): Promise<{ items: VoucherDto[]; total: number }> => {
    const path = `/api/v1/accounting/vouchers?limit=${encodeURIComponent(String(limit))}&offset=${encodeURIComponent(String(offset))}`;
    const contextHeaders: Record<string, string> =
      expectedClientContext && isClientPlanePath(path)
        ? { 'X-Client-Context': expectedClientContext }
        : {};
    const res = await fetch(path, {
      credentials: 'include',
      headers: { 'Content-Type': 'application/json', ...contextHeaders },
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
    const items = (await res.json()) as VoucherDto[];
    const rawTotal = res.headers.get('X-Total-Count');
    const total = rawTotal ? Number(rawTotal) : items.length;
    return { items, total: Number.isFinite(total) ? total : items.length };
  },
  createVoucher: (payload: PostVoucherRequest) =>
    apiFetch<VoucherDto>('/api/v1/accounting/vouchers', { method: 'POST', body: JSON.stringify(payload) }),
  getVoucher: (id: number | string) =>
    apiFetch<VoucherDetailDto>(`/api/v1/accounting/vouchers/${encodeURIComponent(String(id))}`),
  voidVoucher: (id: number | string, reason: string) =>
    apiFetch<{ id: number; status: string }>(
      `/api/v1/accounting/vouchers/${encodeURIComponent(String(id))}/void`,
      { method: 'POST', body: JSON.stringify({ reason }) },
    ),
  generalLedger: (accountCode?: string, fromDate?: string, toDate?: string) => {
    const qs = new URLSearchParams();
    if (accountCode) qs.set('account_code', accountCode);
    if (fromDate) qs.set('from_date', fromDate);
    if (toDate) qs.set('to_date', toDate);
    const query = qs.toString() ? `?${qs.toString()}` : '';
    return apiFetch<GeneralLedgerResponseDto>(`/api/v1/accounting/general-ledger${query}`);
  },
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
  invoice_serial?: string;
  invoice_no?: string;
  invoice_date?: string;
  partner_tax_code?: string;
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
  currency_code?: string | null;
  exchange_rate?: string;
  open_foreign_amount?: string | null;
}

export interface UnappliedCreditDto {
  voucher_id: number;
  voucher_number: string;
  posting_date: string;
  partner_id: number;
  original_amount: string;
  allocated_amount: string;
  unapplied_amount: string;
  currency_code: string;
  exchange_rate: string;
  unapplied_foreign_amount?: string | null;
}

export interface ClearDebtItemDto {
  settlement_voucher_id: number;
  invoice_voucher_id: number;
  amount: string;
  foreign_amount?: string;
}

export interface ClearDebtPayload {
  partner_type: 'CUSTOMER' | 'SUPPLIER';
  partner_id: number;
  clearing_date: string;
  currency_code?: string;
  idempotency_key: string;
  items: ClearDebtItemDto[];
}

export interface ClearDebtResponse {
  clearing_run_id: number;
  partner_type: 'CUSTOMER' | 'SUPPLIER';
  partner_id: number;
  total_cleared_vnd: string;
  fx_gain_515: string;
  fx_loss_635: string;
  fx_voucher_id?: number | null;
  cleared_count: number;
  replayed: boolean;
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
  currency_code?: string;
  exchange_rate?: string;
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
  currency_code?: string;
  exchange_rate?: string;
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
  currency_code?: string;
  exchange_rate?: string;
  realized_fx_gain_loss?: string;
  replayed: boolean;
}

export interface CashOverviewRowDto {
  voucher_id: number;
  voucher_number: string;
  posting_date: string;
  description: string;
  status: string;
  receipt: string;
  payment: string;
  is_transfer: boolean;
}

export interface CashOverviewDto {
  cash_balance: string;
  bank_balance: string;
  total_receipts: string;
  total_payments: string;
  rows: CashOverviewRowDto[];
}

export interface CashBookRowDto {
  voucher_id: number;
  voucher_number: string;
  posting_date: string;
  description: string;
  receipt: string;
  payment: string;
  balance: string;
}

export interface CashBookDto {
  account: string;
  period_code: string;
  opening: string;
  rows: CashBookRowDto[];
  closing: string;
}

export interface CashTransferPayload {
  from_account: string;
  to_account: string;
  amount: string;
  posting_date: string;
  description: string;
  idempotency_key: string;
}

export interface DirectCashPayload {
  tx_type: 'CASH_IN' | 'CASH_OUT' | 'BANK_IN' | 'BANK_OUT';
  cash_account_code?: string;
  counterpart_account: string;
  amount: string;
  vat_amount?: string;
  posting_date: string;
  description: string;
  invoice_serial?: string;
  invoice_no?: string;
  invoice_date?: string;
  partner_tax_code?: string;
  idempotency_key: string;
}

export const cashHubApi = {
  overview: (params: { from?: string; to?: string; account_type?: string }) => {
    const qs = new URLSearchParams();
    if (params.from) qs.set('from', params.from);
    if (params.to) qs.set('to', params.to);
    if (params.account_type && params.account_type !== 'ALL') qs.set('account_type', params.account_type);
    const q = qs.toString();
    return apiFetch<CashOverviewDto>(`/api/v1/treasury/cash/overview${q ? `?${q}` : ''}`);
  },
  book: (account: string, periodCode: string) =>
    apiFetch<CashBookDto>(
      `/api/v1/treasury/cash/book?account=${encodeURIComponent(account)}&period_code=${encodeURIComponent(periodCode)}`,
    ),
  postTransfer: (payload: CashTransferPayload) =>
    apiFetch<{ replayed: boolean }>('/api/v1/treasury/cash/transfers', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  postDirect: (payload: DirectCashPayload) =>
    apiFetch<{ replayed: boolean }>('/api/v1/treasury/cash/transactions', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
};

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
  listUnappliedCredits: (partnerType: 'CUSTOMER' | 'SUPPLIER', partnerId?: number) => {
    const params = new URLSearchParams({ partner_type: partnerType });
    if (partnerId !== undefined) {
      params.set('partner_id', String(partnerId));
    }
    return apiFetch<UnappliedCreditDto[]>(
      `/api/v1/treasury/ar-ap/unapplied-credits?${params.toString()}`,
    );
  },
  clearDebt: (payload: ClearDebtPayload) =>
    apiFetch<ClearDebtResponse>('/api/v1/treasury/ar-ap/clear', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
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
  invoice_serial?: string;
  invoice_no?: string;
  invoice_date?: string;
  partner_tax_code?: string;
}

export interface PurchaseInvoiceResult {
  voucher: VoucherDto;
  total_inventory_value?: string;
  vat_amount?: string;
  total_payable?: string;
  freight_allocations?: string[];
  replayed: boolean;
}

export type ServicePaymentMode = 'CREDIT' | 'CASH' | 'BANK';

export interface ServicePurchaseLinePayload {
  description: string;
  debit_account_code: string;
  amount: string;
  vat_rate?: string;
  vat_amount?: string;
  vat_account_code?: string;
}

export interface ServicePurchasePayload {
  supplier_id: number;
  posting_date: string;
  payment_mode: ServicePaymentMode;
  cash_account_code?: string;
  credit_account_code?: string;
  due_date?: string;
  description: string;
  idempotency_key: string;
  lines: ServicePurchaseLinePayload[];
  invoice_serial?: string;
  invoice_no?: string;
  invoice_date?: string;
  partner_tax_code?: string;
}

export interface ServicePurchaseResult {
  voucher: VoucherDto;
  payment_mode: ServicePaymentMode;
  subtotal: string;
  vat_total: string;
  grand_total: string;
  ap_open_amount: string;
  replayed: boolean;
}

export interface ServiceSaleLinePayload {
  description: string;
  credit_account_code: string;
  amount: string;
  vat_rate?: string;
  vat_amount?: string;
  vat_account_code?: string;
}

export interface ServiceSalePayload {
  customer_id: number;
  posting_date: string;
  payment_mode: ServicePaymentMode;
  cash_account_code?: string;
  debit_account_code?: string;
  due_date?: string;
  description: string;
  idempotency_key: string;
  lines: ServiceSaleLinePayload[];
  invoice_serial?: string;
  invoice_no?: string;
  invoice_date?: string;
  partner_tax_code?: string;
}

export interface ServiceSaleResult {
  voucher: VoucherDto;
  payment_mode: ServicePaymentMode;
  subtotal: string;
  vat_total: string;
  grand_total: string;
  ar_open_amount: string;
  replayed: boolean;
}

export interface SaleInvoiceLinePayload {
  item_id: number;
  qty: string;
  unit_price: string;
  revenue_account_code?: string;
  vat_rate?: string;
  vat_amount?: string;
  vat_account_code?: string;
}

export interface SaleInvoicePayload {
  customer_id: number;
  warehouse_id: number;
  posting_date: string;
  payment_mode: ServicePaymentMode;
  cash_account_code?: string;
  debit_account_code?: string;
  due_date?: string;
  description: string;
  idempotency_key: string;
  lines: SaleInvoiceLinePayload[];
  invoice_serial?: string;
  invoice_no?: string;
  invoice_date?: string;
  partner_tax_code?: string;
}

export interface SaleInvoiceResult {
  voucher: VoucherDto;
  payment_mode: ServicePaymentMode;
  subtotal: string;
  vat_total: string;
  grand_total: string;
  total_cogs: string;
  ar_open_amount: string;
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

export interface EInvoicePartyDto {
  tax_code: string;
  name: string;
  address: string;
}

export interface EInvoiceLineDto {
  line_no: number;
  item_name: string;
  uom: string;
  qty: string;
  unit_price: string;
  vat_rate: string;
  net_amount: string;
  vat_amount: string;
}

export interface ParsedEInvoiceDto {
  mode: 'INPUT' | 'OUTPUT';
  invoice_serial: string;
  invoice_no: string;
  invoice_date: string;
  currency_code: string;
  seller: EInvoicePartyDto;
  buyer: EInvoicePartyDto;
  partner_matched: boolean;
  matched_partner_id: number | null;
  matched_partner_name: string | null;
  duplicate_voucher_id: number | null;
  duplicate_voucher_number: string | null;
  lines: EInvoiceLineDto[];
  total_net: string;
  total_vat: string;
  total_gross: string;
}

export const tradingApi = {
  parseEInvoiceXml: (mode: 'INPUT' | 'OUTPUT', xml_content: string) =>
    apiFetch<ParsedEInvoiceDto>('/api/v1/trading/einvoice/parse', {
      method: 'POST',
      body: JSON.stringify({ mode, xml_content }),
    }),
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
  postServicePurchase: (payload: ServicePurchasePayload) =>
    apiFetch<ServicePurchaseResult>('/api/v1/trading/service-purchases', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  postServiceSale: (payload: ServiceSalePayload) =>
    apiFetch<ServiceSaleResult>('/api/v1/trading/service-sales', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  postSaleInvoice: (payload: SaleInvoicePayload) =>
    apiFetch<SaleInvoiceResult>('/api/v1/trading/sale-invoices', {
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

export interface InventoryBalanceDto {
  warehouse_id: number;
  warehouse_code: string;
  warehouse_name: string;
  item_id: number;
  item_sku: string;
  item_name: string;
  uom: string;
  qty_on_hand: string;
  avg_unit_cost: string;
  total_value: string;
}

export type InventoryVoucherType = 'RECEIPT' | 'ISSUE' | 'TRANSFER';

export interface InventoryVoucherLinePayload {
  item_id: number;
  qty: string;
  unit_cost?: string;
}

export interface InventoryVoucherPayload {
  movement_type: InventoryVoucherType;
  warehouse_id: number;
  to_warehouse_id?: number;
  counterpart_account_code?: string;
  posting_date: string;
  description: string;
  idempotency_key: string;
  lines: InventoryVoucherLinePayload[];
}

export interface InventoryVoucherResult {
  movement_type: InventoryVoucherType;
  voucher: VoucherDto | null;
  total_qty: string;
  total_value: string;
  gl_impact: boolean;
  replayed: boolean;
}

export const inventoryApi = {
  listMovements: () => apiFetch<InventoryMovementSummaryDto[]>('/api/v1/trading/movements'),
  listBalances: (warehouseId?: number) =>
    apiFetch<InventoryBalanceDto[]>(
      warehouseId !== undefined
        ? `/api/v1/trading/inventory-balances?warehouse_id=${warehouseId}`
        : '/api/v1/trading/inventory-balances',
    ),
  postVoucher: (payload: InventoryVoucherPayload) =>
    apiFetch<InventoryVoucherResult>('/api/v1/trading/inventory-vouchers', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  createMovement: (payload: Record<string, unknown>) =>
    apiFetch<void>('/api/v1/accounting/inventory', { method: 'POST', body: JSON.stringify(payload) }),
  runValuation: (period: string) =>
    apiFetch<void>(`/api/v1/accounting/inventory/valuation?period=${encodeURIComponent(period)}`, { method: 'POST' }),
};

export type ArApReconciliationDto = components['schemas']['ArApReconciliation'];
export type ArApSummaryDto = components['schemas']['ArApSummary'];
export type PartnerBalanceDto = components['schemas']['PartnerBalance'];
export type VatSummaryDto = components['schemas']['VatSummary'];
export interface BalanceSheetLineDto {
  code: string;
  name_vi: string;
  opening_amount: string;
  closing_amount: string;
}

export type IncomeStatementDto = components['schemas']['IncomeStatement'] & {
  regime_code?: string;
  form_code?: string;
  gross_revenue?: string;
  revenue_deductions?: string;
  financial_income?: string;
  financial_expenses?: string;
  selling_expenses?: string;
  admin_expenses?: string;
  operating_profit?: string;
  other_income?: string;
  other_expenses?: string;
  cit_expense?: string;
  prior_period?: IncomeStatementDto | null;
};
export type BalanceSheetDto = components['schemas']['BalanceSheet'] & {
  regime_code?: string;
  form_code?: string;
  fiscal_year_start?: string;
  lines?: BalanceSheetLineDto[];
};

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
  financialNotes: (asOf: string, periodCode: string) =>
    apiFetch<FinancialNotesDto>(
      `/api/v1/reports/financial-notes?as_of=${encodeURIComponent(asOf)}&period_code=${encodeURIComponent(periodCode)}`,
    ),
  cashFlow: (fromDate: string, toDate: string) =>
    apiFetch<CashFlowStatementDto>(
      `/api/v1/reports/cash-flow?from_date=${encodeURIComponent(fromDate)}&to_date=${encodeURIComponent(toDate)}`,
    ),
  downloadHtkkBctcXml: (asOf: string, periodCode: string) =>
    downloadClientXml(
      `/api/v1/reports/htkk/bctc?as_of=${encodeURIComponent(asOf)}&period_code=${encodeURIComponent(periodCode)}`,
      `BCTC_${asOf}.xml`,
    ),
  downloadExcel: (
    book: 'nkc' | 'general-ledger' | 'trial-balance' | 'ar-ap' | 'inventory-card' | 'b01-dn' | 'b02-dn' | 'b03-dn',
    params?: { period_code?: string; as_of?: string; account_code?: string },
  ) => {
    const qs = new URLSearchParams();
    if (params?.period_code) qs.set('period_code', params.period_code);
    if (params?.as_of) qs.set('as_of', params.as_of);
    if (params?.account_code) qs.set('account_code', params.account_code);
    const query = qs.toString() ? `?${qs.toString()}` : '';
    return downloadClientXml(`/api/v1/reports/excel/${book}${query}`, `${book}.xlsx`);
  },
};

export interface ProviderUserDto {
  id: number;
  username: string;
  full_name: string;
  role: ProviderRole;
  is_active: boolean;
}

export interface FirmSettingsDto {
  firm_name: string;
  backup_dir: string;
  default_regime: 'TT99_2025' | 'TT133_2016';
}

export const firmUsersApi = {
  list: () => apiFetch<ProviderUserDto[]>('/api/v1/firm/users'),
  create: (payload: { username: string; password: string; full_name: string; role: ProviderRole }) =>
    apiFetch<ProviderUserDto>('/api/v1/firm/users', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  update: (id: number, payload: { role?: ProviderRole; is_active?: boolean }) =>
    apiFetch<ProviderUserDto>(`/api/v1/firm/users/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    }),
};

export const firmSettingsApi = {
  get: () => apiFetch<FirmSettingsDto>('/api/v1/firm/settings'),
  update: (payload: FirmSettingsDto) =>
    apiFetch<FirmSettingsDto>('/api/v1/firm/settings', {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
};

export interface StatutoryPolicyParamDto {
  id: number;
  param_key: string;
  param_value: string;
  effective_from: string;
  effective_to: string | null;
  legal_basis: string;
  description: string;
}

export const policyParamsApi = {
  list: (asOf?: string) => {
    const qs = asOf ? `?as_of=${encodeURIComponent(asOf)}` : '';
    return apiFetch<StatutoryPolicyParamDto[]>(`/api/v1/firm/policy-params${qs}`);
  },
  create: (payload: {
    param_key: string;
    param_value: string;
    effective_from: string;
    effective_to?: string | null;
    legal_basis: string;
    description: string;
  }) =>
    apiFetch<StatutoryPolicyParamDto>('/api/v1/firm/policy-params', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
};

export interface StoredDocumentDto {
  id: number;
  doc_type: 'INVOICE' | 'RECEIPT' | 'CONTRACT' | 'OTHER';
  file_name: string;
  sha256_hex: string;
  linked_voucher_id: number | null;
  content_type: string | null;
  byte_size: number | null;
  has_file: boolean;
}

export const documentsApi = {
  list: () => apiFetch<StoredDocumentDto[]>('/api/v1/documents'),
  upload: (payload: {
    doc_type: 'INVOICE' | 'RECEIPT' | 'CONTRACT' | 'OTHER';
    file_name: string;
    content_type: string;
    content_base64: string;
    linked_voucher_id?: number | null;
  }) =>
    apiFetch<StoredDocumentDto>('/api/v1/documents/upload', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  download: (id: number, fileName: string) =>
    downloadClientXml(`/api/v1/documents/${id}/download`, fileName),
};

export interface FixedAssetDto {
  id: number;
  code: string;
  name: string;
  asset_account: string;
  accum_account: string;
  expense_account: string;
  original_cost: string;
  accumulated_depreciation: string;
  remaining_nbv: string;
  useful_life_months: number;
  start_date: string;
  is_active: boolean;
}

export interface CreateFixedAssetPayload {
  code: string;
  name: string;
  asset_account?: string;
  accum_account?: string;
  expense_account?: string;
  original_cost: string;
  opening_accumulated_depreciation?: string;
  useful_life_months: number;
  start_date: string;
}

export interface PatchFixedAssetRequest {
  name?: string;
  expense_account?: string;
  is_active?: boolean;
}

export interface DepreciationScheduleLineDto {
  id: number;
  run_id: number;
  asset_id: number;
  asset_code: string;
  asset_name: string;
  original_cost: string;
  period_code: string;
  expense_account: string;
  opening_accumulated: string;
  depreciation_amount: string;
  closing_accumulated: string;
  remaining_nbv: string;
  voucher_id: number | null;
  voucher_number: string | null;
}

export interface FixedAssetDetailDto {
  asset: FixedAssetDto;
  depreciation_history: DepreciationScheduleLineDto[];
  disposal: FixedAssetDisposalDto | null;
}

export interface PrepaidExpenseDto {
  id: number;
  code: string;
  name: string;
  prepaid_account: string;
  expense_account: string;
  total_amount: string;
  amortized_amount: string;
  remaining_amount: string;
  useful_life_months: number;
  start_date: string;
  is_active: boolean;
}

export interface CreatePrepaidExpensePayload {
  code: string;
  name: string;
  prepaid_account?: string;
  expense_account?: string;
  total_amount: string;
  useful_life_months: number;
  start_date: string;
}

export interface PeriodRunResponseDto {
  period_code: string;
  total_amount: string;
  voucher_id: number | null;
  item_count: number;
  replayed: boolean;
}

export interface DisposeAssetPayload {
  disposal_date: string;
  reason: string;
  proceeds_amount?: string;
  vat_rate?: string;
  settlement_account?: string;
  customer_id?: number;
  idempotency_key: string;
}

export interface FixedAssetDisposalDto {
  id: number;
  asset_id: number;
  disposal_date: string;
  period_code: string;
  reason: string;
  original_cost: string;
  accumulated_depreciation: string;
  net_book_value: string;
  proceeds_amount: string;
  vat_rate: string;
  vat_amount: string;
  settlement_account?: string | null;
  voucher_id: number;
  created_at: string;
}

export const assetsApi = {
  listFixedAssets: () => apiFetch<FixedAssetDto[]>('/api/v1/assets/fixed-assets'),
  getFixedAssetDetail: (assetId: number) =>
    apiFetch<FixedAssetDetailDto>(`/api/v1/assets/fixed-assets/${assetId}`),
  createFixedAsset: (payload: CreateFixedAssetPayload) =>
    apiFetch<FixedAssetDto>('/api/v1/assets/fixed-assets', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  updateFixedAsset: (assetId: number, payload: PatchFixedAssetRequest) =>
    apiFetch<FixedAssetDto>(`/api/v1/assets/fixed-assets/${assetId}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    }),
  getDepreciationSchedule: (periodCode?: string) =>
    apiFetch<DepreciationScheduleLineDto[]>(
      periodCode
        ? `/api/v1/assets/depreciation-schedule?period_code=${encodeURIComponent(periodCode)}`
        : '/api/v1/assets/depreciation-schedule',
    ),
  disposeAsset: (assetId: number, payload: DisposeAssetPayload) =>
    apiFetch<FixedAssetDisposalDto>(`/api/v1/assets/${assetId}/dispose`, {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  listDisposals: () => apiFetch<FixedAssetDisposalDto[]>('/api/v1/assets/disposals'),
  depreciatePeriod: (period_code: string, idempotency_key: string) =>
    apiFetch<PeriodRunResponseDto>('/api/v1/assets/depreciate-period', {
      method: 'POST',
      body: JSON.stringify({ period_code, idempotency_key }),
    }),
  listPrepaidExpenses: () => apiFetch<PrepaidExpenseDto[]>('/api/v1/assets/prepaid'),
  createPrepaidExpense: (payload: CreatePrepaidExpensePayload) =>
    apiFetch<PrepaidExpenseDto>('/api/v1/assets/prepaid', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  amortizePeriod: (period_code: string, idempotency_key: string) =>
    apiFetch<PeriodRunResponseDto>('/api/v1/assets/amortize-period', {
      method: 'POST',
      body: JSON.stringify({ period_code, idempotency_key }),
    }),
};

export interface DepartmentDto {
  id: number;
  code: string;
  name: string;
  default_expense_account: string;
  is_active: boolean;
}

export interface EmployeeDto {
  id: number;
  code: string;
  full_name: string;
  department_id: number | null;
  base_salary: string;
  insurance_salary: string;
  dependents_count: number;
  is_active: boolean;
}

export interface PayrollRunDto {
  id: number;
  period_code: string;
  voucher_id: number;
  total_gross: string;
  total_employer_ins: string;
  total_employee_ins: string;
  total_pit: string;
  total_net: string;
}

export interface RunPayrollResponseDto {
  run: PayrollRunDto;
  replayed: boolean;
}

export interface PayrollAdjustmentDto {
  id: number;
  period_code: string;
  reference_period_code: string;
  voucher_id: number;
  delta_gross: string;
  delta_employer_ins: string;
  delta_employee_ins: string;
  delta_pit: string;
  delta_net: string;
  reason: string;
  created_at: string;
}

export interface CreatePayrollAdjustmentRequest {
  period_code: string;
  reference_period_code: string;
  delta_gross: string;
  delta_employer_ins: string;
  delta_employee_ins: string;
  delta_pit: string;
  delta_net: string;
  expense_account_code: string;
  reason: string;
  idempotency_key: string;
}

export interface RunPayrollAdjustmentResponseDto {
  adjustment: PayrollAdjustmentDto;
  replayed: boolean;
}

export interface GeneralLedgerEntryDto {
  voucher_id: number;
  voucher_number: string;
  posting_date: string;
  period_code: string;
  description: string;
  account_code: string;
  account_name: string;
  debit: string;
  credit: string;
  status: string;
}

export interface GeneralLedgerResponseDto {
  from_date: string;
  to_date: string;
  account_code: string | null;
  opening_debit: string;
  opening_credit: string;
  period_debit: string;
  period_credit: string;
  closing_debit: string;
  closing_credit: string;
  entries: GeneralLedgerEntryDto[];
}

export interface CashFlowLineDto {
  code: string;
  name_vi: string;
  amount: string;
}

export interface CashFlowStatementDto {
  from_date: string;
  to_date: string;
  operating_cash_flow: string;
  investing_cash_flow: string;
  financing_cash_flow: string;
  net_cash_flow: string;
  opening_cash: string;
  closing_cash: string;
  is_reconciled: boolean;
  lines: CashFlowLineDto[];
}

export interface AuditLogEntryDto {
  id: number;
  actor_user_id: number;
  actor_username: string;
  action: string;
  entity_type: string;
  entity_id: string;
  details: Record<string, unknown> | null;
  created_at: string;
}

export interface ConstructionProjectDto {
  id: number;
  code: string;
  name: string;
  contract_value: string;
  status: string;
}

export interface ServiceContractDto {
  id: number;
  code: string;
  customer_id: number;
  title: string;
  contract_value: string;
  status: string;
}

export interface ProjectWipSummaryDto {
  project_id: number;
  code: string;
  name: string;
  contract_value: string;
  actual_cost: string;
  variance: string;
  status: string;
}

export const industriesApi = {
  listProjects: () => apiFetch<ConstructionProjectDto[]>('/api/v1/construction/projects'),
  getProjectWipSummary: (id: number) =>
    apiFetch<ProjectWipSummaryDto>(`/api/v1/construction/projects/${id}/wip-summary`),
  listContracts: () => apiFetch<ServiceContractDto[]>('/api/v1/services/contracts'),
};

export interface BackupManifestDto {
  version: string;
  company_id: string;
  regime_code: string;
  created_at: string;
  created_by: number;
  row_counts: Record<string, number>;
  sha256_checksum: string;
}

export interface ClientBackupBundleDto {
  manifest: BackupManifestDto;
  data: Record<string, unknown[]>;
}

export interface BackupVerifyResultDto {
  valid: boolean;
  company_id: string;
  expected_sha256: string;
  computed_sha256: string;
}

export interface BackupRestoreResultDto {
  restored: boolean;
  company_id: string;
  sha256_checksum: string;
  restored_counts: Record<string, number>;
}

export const opsApi = {
  listAuditLogs: (search?: string, limit = 100) => {
    const qs = new URLSearchParams({ limit: String(limit) });
    if (search?.trim()) qs.set('search', search.trim());
    return apiFetch<AuditLogEntryDto[]>(`/api/v1/ops/audit-logs?${qs.toString()}`);
  },
  exportBackup: () =>
    apiFetch<ClientBackupBundleDto>('/api/v1/ops/backup', { method: 'POST' }),
  verifyBackup: (bundle: ClientBackupBundleDto) =>
    apiFetch<BackupVerifyResultDto>('/api/v1/ops/backup/verify', {
      method: 'POST',
      body: JSON.stringify(bundle),
    }),
  restoreBackup: (bundle: ClientBackupBundleDto) =>
    apiFetch<BackupRestoreResultDto>('/api/v1/ops/backup/restore', {
      method: 'POST',
      body: JSON.stringify(bundle),
    }),
};

export const payrollApi = {
  listRuns: (periodCode?: string) => {
    const qs = periodCode ? `?period_code=${encodeURIComponent(periodCode)}` : '';
    return apiFetch<PayrollRunDto[]>(`/api/v1/payroll/runs${qs}`);
  },
  runPayroll: (period_code: string, idempotency_key: string) =>
    apiFetch<RunPayrollResponseDto>('/api/v1/payroll/runs', {
      method: 'POST',
      body: JSON.stringify({ period_code, idempotency_key }),
    }),
  listAdjustments: () => apiFetch<PayrollAdjustmentDto[]>('/api/v1/payroll/adjustments'),
  createAdjustment: (payload: CreatePayrollAdjustmentRequest) =>
    apiFetch<RunPayrollAdjustmentResponseDto>('/api/v1/payroll/adjustments', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  listDepartments: () => apiFetch<DepartmentDto[]>('/api/v1/mdm/departments'),
  createDepartment: (payload: { code: string; name: string; default_expense_account?: string }) =>
    apiFetch<DepartmentDto>('/api/v1/mdm/departments', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  listEmployees: () => apiFetch<EmployeeDto[]>('/api/v1/mdm/employees'),
  createEmployee: (payload: {
    code: string;
    full_name: string;
    department_id?: number | null;
    base_salary: string;
    insurance_salary: string;
    dependents_count: number;
  }) =>
    apiFetch<EmployeeDto>('/api/v1/mdm/employees', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
};

export interface ExchangeRateDto {
  id: number;
  currency_code: string;
  rate_date: string;
  rate: string;
}

export interface FxMonetaryItemPayload {
  account_code: string;
  is_asset: boolean;
  foreign_amount: string;
  book_vnd_amount: string;
}

export interface FxRevaluationDto {
  period_code: string;
  currency_code: string;
  closing_rate: string;
  net_fx_diff: string;
  voucher_id: number | null;
  replayed: boolean;
}

export const fxApi = {
  listRates: () => apiFetch<ExchangeRateDto[]>('/api/v1/accounting/exchange-rates'),
  upsertRate: (payload: { currency_code: string; rate_date: string; rate: string }) =>
    apiFetch<ExchangeRateDto>('/api/v1/accounting/exchange-rates', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  revaluePeriod: (
    periodCode: string,
    payload: {
      currency_code: string;
      closing_rate: string;
      monetary_items: FxMonetaryItemPayload[];
      idempotency_key: string;
    },
  ) =>
    apiFetch<FxRevaluationDto>(
      `/api/v1/accounting/periods/${encodeURIComponent(periodCode)}/fx-revaluation`,
      { method: 'POST', body: JSON.stringify(payload) },
    ),
};

export interface VatLedgerRowDto {
  voucher_id: number;
  voucher_number: string;
  posting_date: string;
  direction: 'INPUT' | 'OUTPUT';
  invoice_serial: string | null;
  invoice_no: string | null;
  invoice_date: string | null;
  partner_tax_code: string | null;
  description: string;
  vat_amount: string;
}

export interface CitProvisionDto {
  period_code: string;
  accounting_profit: string;
  non_deductible_expenses: string;
  loss_carryforward: string;
  tax_rate: string;
  cit_amount: string;
  voucher_id: number | null;
  replayed: boolean;
}

export interface NoteAccountBalanceDto {
  account_code: string;
  name_vi: string;
  balance: string;
}

export interface FinancialNotesDto {
  as_of: string;
  period_code: string;
  company: {
    company_id: string;
    legal_name: string;
    regime_code: string;
    fiscal_year_start_month: number;
    functional_currency: string;
  } | null;
  cash_breakdown: NoteAccountBalanceDto[];
  fixed_assets: NoteAccountBalanceDto[];
  inventory_summary: Array<{ sku: string; name: string; qty_on_hand: string; total_value: string }>;
  taxes: NoteAccountBalanceDto[];
  equity: NoteAccountBalanceDto[];
  pnl_breakdown: IncomeStatementDto;
}

export const taxApi = {
  vatLedger: (periodCode: string, direction?: 'INPUT' | 'OUTPUT') => {
    const dir = direction ? `&direction=${direction}` : '';
    return apiFetch<VatLedgerRowDto[]>(
      `/api/v1/tax/vat-ledger?period_code=${encodeURIComponent(periodCode)}${dir}`,
    );
  },
  postCitProvision: (payload: {
    period_code: string;
    non_deductible_expenses: string;
    loss_carryforward: string;
    tax_rate?: string;
    idempotency_key: string;
  }) =>
    apiFetch<CitProvisionDto>('/api/v1/tax/cit-provision', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
  downloadHtkkVatXml: (periodCode: string) =>
    downloadClientXml(
      `/api/v1/tax/htkk/vat-01gtgt?period_code=${encodeURIComponent(periodCode)}`,
      `01_GTGT_${periodCode}.xml`,
    ),
  downloadHtkkCit03TndnXml: (taxYear: number) =>
    downloadClientXml(
      `/api/v1/reports/htkk/cit-03tndn?year=${encodeURIComponent(String(taxYear))}`,
      `03_TNDN_${taxYear}.xml`,
    ),
  downloadHtkkPit05QttXml: (taxYear: number) =>
    downloadClientXml(
      `/api/v1/reports/htkk/pit-05qtt?year=${encodeURIComponent(String(taxYear))}`,
      `05_QTT_TNCN_${taxYear}.xml`,
    ),
};
