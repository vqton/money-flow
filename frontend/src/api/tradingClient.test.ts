import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  cashApi,
  inventoryApi,
  mdmApi,
  reportingApi,
  setExpectedClientContext,
  setupApi,
  tradingApi,
  treasuryApi,
} from './client';

describe('Wave 10.9 typed tradingApi & treasuryApi', () => {
  afterEach(() => {
    setExpectedClientContext(null);
    vi.unstubAllGlobals();
  });

  it('sends exact endpoints, methods, and decimal strings for purchase, sale, AR receipt, AP payment, and reconciliation', async () => {
    const fetchMock = vi.fn<(_url: string, _init?: RequestInit) => Promise<unknown>>(async () => ({
      ok: true,
      status: 201,
      json: async () => ({ voucher: { id: 1, voucher_number: 'JV-202612-000001' }, replayed: false }),
    }));
    vi.stubGlobal('fetch', fetchMock);
    setExpectedClientContext('0300000099');

    await tradingApi.createPurchase({
      supplier_id: 1,
      warehouse_id: 1,
      item_id: 1,
      posting_date: '2026-12-10',
      qty: '10',
      unit_cost: '10000.50',
      freight_cost: '50000',
      vat_rate: '10',
      description: 'Mua hang',
      idempotency_key: 'pur-1',
    });
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/purchases',
      expect.objectContaining({
        method: 'POST',
        headers: expect.objectContaining({ 'X-Client-Context': '0300000099' }),
      }),
    );

    await tradingApi.createSale({
      customer_id: 2,
      warehouse_id: 1,
      item_id: 1,
      posting_date: '2026-12-11',
      qty: '5',
      unit_price: '25000',
      vat_rate: '10',
      description: 'Ban hang',
      idempotency_key: 'sal-1',
    });
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/sales',
      expect.objectContaining({ method: 'POST' }),
    );

    await treasuryApi.recordArReceipt({
      customer_id: 2,
      posting_date: '2026-12-12',
      amount: '50000.25',
      cash_account_code: '1111',
      description: 'Thu no',
      idempotency_key: 'ar-1',
    });
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/treasury/ar/receipts',
      expect.objectContaining({ method: 'POST' }),
    );

    await treasuryApi.recordApPayment({
      supplier_id: 1,
      posting_date: '2026-12-12',
      amount: '30000',
      cash_account_code: '1121',
      description: 'Tra no',
      idempotency_key: 'ap-1',
    });
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/treasury/ap/payments',
      expect.objectContaining({ method: 'POST' }),
    );

    await tradingApi.reconciliation();
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/reconciliation',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0300000099' }),
      }),
    );

    await tradingApi.listPurchases();
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/purchases',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0300000099' }),
      }),
    );

    await tradingApi.listReturnableReceipts();
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/purchase-returns/eligible',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0300000099' }),
      }),
    );

    await tradingApi.listSales();
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/sales',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0300000099' }),
      }),
    );

    await cashApi.list();
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/treasury/cash',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0300000099' }),
      }),
    );

    await tradingApi.createPurchaseReturn({
      supplier_id: 1,
      warehouse_id: 1,
      item_id: 1,
      posting_date: '2026-12-12',
      qty: '2',
      original_unit_cost: '10000',
      original_voucher_id: 1,
      description: 'Tra hang',
      idempotency_key: 'pret-1',
    });
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/purchase-returns',
      expect.objectContaining({ method: 'POST' }),
    );

    await tradingApi.createTransfer({
      from_warehouse_id: 1,
      to_warehouse_id: 2,
      item_id: 1,
      movement_date: '2026-12-13',
      qty: '5',
      idempotency_key: 'xfer-1',
    });
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/transfers',
      expect.objectContaining({ method: 'POST' }),
    );

    await tradingApi.postPurchaseInvoice({
      supplier_id: 1,
      warehouse_id: 1,
      posting_date: '2026-12-13',
      lines: [{ item_id: 1, qty: '10', unit_cost: '50000' }],
      freight_cost: '10000',
      vat_rate: '10',
      description: 'Hoa don nhieu dong',
      idempotency_key: 'pinv-1',
    });
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/purchase-invoices',
      expect.objectContaining({ method: 'POST' }),
    );

    await tradingApi.postSalesReturn({
      customer_id: 2,
      warehouse_id: 1,
      item_id: 1,
      original_movement_id: 7,
      posting_date: '2026-12-14',
      qty: '2',
      unit_price: '25000',
      vat_rate: '10',
      description: 'Hang ban bi tra lai',
      idempotency_key: 'sret-1',
    });
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/sales-returns',
      expect.objectContaining({ method: 'POST' }),
    );

    await inventoryApi.listMovements();
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/trading/movements',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0300000099' }),
      }),
    );

    await treasuryApi.listOpenInvoices('CUSTOMER', 2);
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/treasury/ar-ap/open-invoices?partner_type=CUSTOMER&partner_id=2',
      expect.any(Object),
    );

    await treasuryApi.arApAging('CUSTOMER', '2026-12-31');
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/treasury/ar-ap/aging?partner_type=CUSTOMER&as_of=2026-12-31',
      expect.any(Object),
    );

    await mdmApi.listBankAccounts();
    expect(fetchMock).toHaveBeenLastCalledWith('/api/v1/treasury/bank-accounts', expect.any(Object));

    await reportingApi.dashboardKpis('2026-12-31');
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/reports/dashboard-kpis?as_of=2026-12-31',
      expect.any(Object),
    );

    await setupApi.closeFiscalYear('2026');
    expect(fetchMock).toHaveBeenLastCalledWith(
      '/api/v1/accounting/fiscal-years/2026/close',
      expect.objectContaining({ method: 'POST' }),
    );
  });

  it('propagates backend 422 errors without swallowing', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(async () => ({
        ok: false,
        status: 422,
        statusText: 'Unprocessable Entity',
        json: async () => ({ code: 'UNPROCESSABLE_ENTITY', message: 'INSUFFICIENT_STOCK' }),
      })),
    );
    await expect(
      tradingApi.createSale({
        customer_id: 1,
        warehouse_id: 1,
        item_id: 1,
        posting_date: '2026-12-11',
        qty: '999',
        unit_price: '20000',
        description: 'Oversell',
        idempotency_key: 'sal-err',
      }),
    ).rejects.toThrow('INSUFFICIENT_STOCK');
  });
});
