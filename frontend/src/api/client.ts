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

export async function apiFetch<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    ...init,
    credentials: 'include',
    headers: {
      'Content-Type': 'application/json',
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
  registerClient: (payload: { company_id: string; legal_name: string; regime: string; industry: string }) =>
    apiFetch<ClientCompany>('/api/v1/firm/clients', {
      method: 'POST',
      body: JSON.stringify(payload),
    }),
};

export interface PeriodDto {
  period_code: string;
  is_closed: boolean;
}

export interface VoucherDto {
  id: string;
  voucher_no: string;
  voucher_date: string;
  posting_date: string;
  description: string;
  total_amount: string;
  status: 'DRAFT' | 'POSTED' | 'REVERSED';
}

export interface CompanyConfigDto {
  company_id: string;
  legal_name: string;
  regime: string;
  costing_method: string;
  block_negative_stock: boolean;
  enable_construction: boolean;
  enable_services: boolean;
}

export const setupApi = {
  getConfig: () => apiFetch<CompanyConfigDto>('/api/v1/accounting/config'),
  updateConfig: (payload: Partial<CompanyConfigDto>) =>
    apiFetch<CompanyConfigDto>('/api/v1/accounting/config', {
      method: 'PUT',
      body: JSON.stringify(payload),
    }),
  listPeriods: () => apiFetch<PeriodDto[]>('/api/v1/accounting/periods'),
  togglePeriod: (periodCode: string, close: boolean) =>
    apiFetch<PeriodDto>(`/api/v1/accounting/periods/${encodeURIComponent(periodCode)}/${close ? 'close' : 'reopen'}`, {
      method: 'POST',
    }),
  listAccounts: () => apiFetch<Array<{ code: string; name: string; nature: string }>>('/api/v1/accounting/accounts'),
  saveOpeningBalances: (rows: Array<{ code: string; debit: string; credit: string }>) =>
    apiFetch<void>('/api/v1/accounting/opening-balances', {
      method: 'POST',
      body: JSON.stringify({ rows }),
    }),
};

export const mdmApi = {
  listPartners: () =>
    apiFetch<Array<{ code: string; mst: string; name: string; type: 'CUSTOMER' | 'SUPPLIER' | 'BOTH'; phone: string }>>(
      '/api/v1/accounting/partners',
    ),
  createPartner: (payload: { code: string; mst: string; name: string; type: string; phone: string }) =>
    apiFetch<void>('/api/v1/accounting/partners', { method: 'POST', body: JSON.stringify(payload) }),
  listItems: () =>
    apiFetch<Array<{ code: string; name: string; uom: string; kind: 'GOODS' | 'SERVICE'; inventory_account: string; vat_rate: string }>>(
      '/api/v1/accounting/items',
    ),
  createItem: (payload: { code: string; name: string; uom: string; kind: string; inventory_account: string; vat_rate: string }) =>
    apiFetch<void>('/api/v1/accounting/items', { method: 'POST', body: JSON.stringify(payload) }),
  listWarehouses: () =>
    apiFetch<Array<{ code: string; name: string; address: string; status: string }>>(
      '/api/v1/accounting/warehouses',
    ),
  createWarehouse: (payload: { code: string; name: string; address: string }) =>
    apiFetch<void>('/api/v1/accounting/warehouses', { method: 'POST', body: JSON.stringify(payload) }),
  listUoms: () =>
    apiFetch<Array<{ code: string; name: string; is_active: boolean }>>('/api/v1/accounting/uoms'),
};

export const glApi = {
  listVouchers: () => apiFetch<VoucherDto[]>('/api/v1/accounting/vouchers'),
  createVoucher: (payload: {
    voucher_no: string;
    voucher_date: string;
    posting_date: string;
    description: string;
    post: boolean;
    lines: Array<{ description: string; debit_account: string; credit_account: string; amount: string }>;
  }) => apiFetch<VoucherDto>('/api/v1/accounting/vouchers', { method: 'POST', body: JSON.stringify(payload) }),
  reverseVoucher: (id: string) =>
    apiFetch<VoucherDto>(`/api/v1/accounting/vouchers/${encodeURIComponent(id)}/reverse`, { method: 'POST' }),
  trialBalance: (period: string) =>
    apiFetch<Array<{ code: string; name: string; open_debit: string; open_credit: string; inc_debit: string; inc_credit: string; close_debit: string; close_credit: string }>>(
      `/api/v1/accounting/reports/trial-balance?period=${encodeURIComponent(period)}`,
    ),
};

export const cashApi = {
  list: () => apiFetch<Array<{ id: string; date: string; voucher_no: string; kind: string; partner: string; amount: string; status: 'DRAFT' | 'POSTED' | 'REVERSED' }>>('/api/v1/accounting/cash'),
  create: (payload: Record<string, unknown>) =>
    apiFetch<void>('/api/v1/accounting/cash', { method: 'POST', body: JSON.stringify(payload) }),
};

export const tradingApi = {
  listPurchases: () => apiFetch<Array<{ id: string; date: string; invoice_no: string; supplier: string; total: string; status: 'DRAFT' | 'POSTED' | 'REVERSED' }>>('/api/v1/accounting/purchases'),
  createPurchase: (payload: Record<string, unknown>) =>
    apiFetch<void>('/api/v1/accounting/purchases', { method: 'POST', body: JSON.stringify(payload) }),
  listSales: () => apiFetch<Array<{ id: string; date: string; invoice_no: string; customer: string; total: string; status: 'DRAFT' | 'POSTED' | 'REVERSED' }>>('/api/v1/accounting/sales'),
  createSale: (payload: Record<string, unknown>) =>
    apiFetch<void>('/api/v1/accounting/sales', { method: 'POST', body: JSON.stringify(payload) }),
};

export const inventoryApi = {
  listMovements: () => apiFetch<Array<{ id: string; date: string; doc_no: string; kind: string; warehouse: string; status: 'DRAFT' | 'POSTED' | 'REVERSED' }>>('/api/v1/accounting/inventory'),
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

export const reportingApi = {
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
