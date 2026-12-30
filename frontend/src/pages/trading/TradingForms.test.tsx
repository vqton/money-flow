import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import {
  PurchaseFormPage,
  computePurchaseLinesPreviewScaled,
  computePurchasePreviewScaled,
} from './PurchaseFormPage';
import {
  ServicePurchaseFormPage,
  computeServiceLineVatScaled,
  computeServicePurchasePreviewScaled,
  mapParsedEInvoiceToServiceLines,
} from './ServicePurchaseFormPage';
import {
  ServiceSaleFormPage,
  computeServiceSalePreviewScaled,
  mapParsedEInvoiceToServiceSaleLines,
} from './ServiceSaleFormPage';
import { PurchaseListPage } from './PurchaseListPage';
import { PurchaseReturnFormPage, computePurchaseReturnPreviewScaled } from './PurchaseReturnFormPage';
import {
  SalesFormPage,
  computeSaleInvoicePreview,
  computeSalePreviewScaled,
} from './SalesFormPage';
import { SalesListPage } from './SalesListPage';
import { SalesReturnFormPage, computeSalesReturnPreviewScaled } from './SalesReturnFormPage';
import { InventoryListPage, computeInventoryKpiScaled } from '../inventory/InventoryListPage';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useQuery: vi.fn(),
    useMutation: vi.fn(),
    useQueryClient: () => ({ invalidateQueries: vi.fn() }),
  };
});

const mockedUseQuery = vi.mocked(useQuery);
const mockedUseMutation = vi.mocked(useMutation);

describe('PurchaseFormPage & SalesFormPage', () => {
  it('computes exact BigInt purchase & sale totals without float drift', () => {
    // 2 * 10000.1 + 5000 = 25000.2 -> +10% VAT = 27500.22
    expect(computePurchasePreviewScaled('2', '10000.1', '5000', '10')).toBe(275_002_200n);
    // 0.1 + 0.2 precision check: qty 3 * 0.1 = 0.3 + 0% VAT
    expect(computeSalePreviewScaled('3', '0.1', '0')).toBe(3_000n);
    expect(computeSalePreviewScaled('0', '100', '10')).toBeNull();
  });

  it('renders PurchaseFormPage closed-period warning and server error', () => {
    mockedUseQuery.mockReturnValue({ data: [], isLoading: false } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: true,
      error: new Error('PERIOD_CLOSED'),
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <PurchaseFormPage
        periods={[{ period_code: '2026-12', start_date: '2026-01-01', end_date: '2099-12-31', is_closed: true }]}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(html).toContain('đã khóa');
    expect(html).toContain('PERIOD_CLOSED');
    expect(html).toContain('Mã chống trùng');
    expect(html).toContain('1. Hàng tiền');
    expect(html).toContain('2. Thuế GTGT');
    expect(html).toContain('3. Chi phí mua hàng');
    expect(html).toContain('Tổng thanh toán');
  });

  it('renders PurchaseFormPage masterDataError alert when suppliers query fails', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('SUPPLIER_LOAD_ERR'),
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<PurchaseFormPage onCancel={vi.fn()} onSaved={vi.fn()} />);
    expect(html).toContain('Không tải được danh mục: SUPPLIER_LOAD_ERR');

    const unmatchedHtml = renderToStaticMarkup(
      <PurchaseFormPage
        periods={[{ period_code: '2020-01', start_date: '2020-01-01', end_date: '2020-01-31', is_closed: false }]}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(unmatchedHtml).toContain('Không có kỳ kế toán nào bao phủ ngày');
    expect(unmatchedHtml).toContain('disabled');
  });

  it('renders SalesFormPage INSUFFICIENT_STOCK error and disabled button while pending', () => {
    mockedUseQuery.mockReturnValue({ data: [], isLoading: false } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: true,
      isError: true,
      error: new Error('INSUFFICIENT_STOCK'),
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <SalesFormPage
        periods={[{ period_code: '2026-12', start_date: '2026-01-01', end_date: '2099-12-31', is_closed: true }]}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(html).toContain('1. Hàng tiền &amp; Xuất kho');
    expect(html).toContain('2. Hóa đơn GTGT &amp; XML HĐĐT');
    expect(html).toContain('3. Diễn giải &amp; Tham chiếu');
    expect(html).toContain('Chưa thu tiền (131)');
    expect(html).toContain('đã khóa');

    const multiSalePreview = computeSaleInvoicePreview([
      { key: 1, item_id: 1, qty: '2', unit_price: '15000000', revenue_account_code: '5111', vat_rate: '10' },
      { key: 2, item_id: 2, qty: '5', unit_price: '300000', revenue_account_code: '5111', vat_rate: '8' },
    ]);
    expect(multiSalePreview.subtotalScaled).toBe(315_000_000_000n);
    expect(multiSalePreview.vatScaled).toBe(31_200_000_000n);
    expect(multiSalePreview.grandTotalScaled).toBe(346_200_000_000n);
    expect(html).toContain('INSUFFICIENT_STOCK');
    expect(html).toContain('Chọn file XML HĐĐT...');
    expect(html).toContain('disabled');
  });

  it('renders PurchaseListPage, SalesListPage, and PurchaseReturnFormPage states', () => {
    expect(computePurchaseReturnPreviewScaled('3', '11000')).toBe(330_000_000n);
    mockedUseQuery.mockReturnValue({
      data: [{ movement_id: 10, voucher_id: 1, id: 1, date: '2026-12-05', invoice_no: 'JV-202612-000001', supplier_id: 1, supplier: 'NCC01', warehouse_id: 1, warehouse: 'Kho 1', item_id: 1, item_sku: 'SP01', qty: '10', original_qty: '10', returned_qty: '4', remaining_qty: '6', unit_cost: '11000', total: '1210000.0000', customer: 'KH01', status: 'POSTED' }],
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: true,
      error: new Error('RETURN_QTY_EXCEEDS_RECEIPT'),
    } as unknown as ReturnType<typeof useMutation>);

    expect(renderToStaticMarkup(<PurchaseListPage onCreateNew={vi.fn()} onPurchaseReturn={vi.fn()} />)).toContain('Trả lại hàng mua');
    expect(renderToStaticMarkup(<SalesListPage onCreateNew={vi.fn()} />)).toContain('KH01');
    const pretHtml = renderToStaticMarkup(<PurchaseReturnFormPage onCancel={vi.fn()} onSaved={vi.fn()} />);
    expect(pretHtml).toContain('RETURN_QTY_EXCEEDS_RECEIPT');
    expect(pretHtml).toContain('Trả lại Hàng mua');
  });

  it('supports multi-line purchase preview, SalesReturnFormPage 521, and InventoryListPage', () => {
    expect(
      computePurchaseLinesPreviewScaled(
        [
          { qty: '2', unit_cost: '10000' },
          { qty: '3', unit_cost: '20000' },
        ],
        '10000',
        '10',
      ),
    ).toBe(990_000_000n);
    expect(computeSalesReturnPreviewScaled('2', '25000', '10')).toBe(550_000_000n);

    mockedUseQuery.mockReturnValue({
      data: [
        {
          id: 7,
          movement_date: '2026-12-10',
          movement_type: 'ISSUE',
          voucher_id: 2,
          voucher_number: 'JV-202612-000002',
          warehouse_id: 1,
          warehouse_name: 'Kho 1',
          item_id: 1,
          item_sku: 'SP01',
          item_name: 'Sản phẩm 1',
          qty: '5',
          unit_cost: '10000',
          total_value: '50000',
          status: 'POSTED',
        },
      ],
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useMutation>);

    const sretHtml = renderToStaticMarkup(<SalesReturnFormPage onCancel={vi.fn()} onSaved={vi.fn()} />);
    expect(sretHtml).toContain('Hàng bán bị trả lại');
    expect(sretHtml).toContain('521');

    const invHtml = renderToStaticMarkup(<InventoryListPage onCreateNew={vi.fn()} />);
    expect(invHtml).toContain('JV-202612-000002');
    expect(invHtml).toContain('SP01');
    expect(invHtml).toContain('1. Nhật ký Nhập / Xuất / Chuyển');
    expect(invHtml).toContain('2. Tồn kho tức thời');

    const kpi = computeInventoryKpiScaled(
      [
        {
          warehouse_id: 1,
          warehouse_code: 'K01',
          warehouse_name: 'Kho 1',
          item_id: 1,
          item_sku: 'SP01',
          item_name: 'Sản phẩm 1',
          uom: 'Cái',
          qty_on_hand: '10',
          avg_unit_cost: '10000',
          total_value: '100000',
        },
      ],
      [
        {
          id: 1,
          movement_date: '2026-12-01',
          movement_type: 'RECEIPT',
          voucher_id: 1,
          voucher_number: 'JV-1',
          warehouse_id: 1,
          warehouse_name: 'Kho 1',
          item_id: 1,
          item_sku: 'SP01',
          item_name: 'Sản phẩm 1',
          qty: '10',
          unit_cost: '10000',
          total_value: '100000',
          status: 'POSTED',
        },
      ],
    );
    expect(kpi.totalBalanceValueScaled).toBe(1_000_000_000n);
    expect(kpi.totalReceiptValueScaled).toBe(1_000_000_000n);
    expect(kpi.skuCount).toBe(1);
  });
});

describe('ServicePurchaseFormPage', () => {
  it('computes exact BigInt service line VAT and totals without float drift', () => {
    expect(computeServiceLineVatScaled('10000000', '10')).toBe(10_000_000_000n);
    expect(computeServiceLineVatScaled('5000000', 'KCT')).toBe(0n);
    expect(computeServiceLineVatScaled('1000001', '10', '100001')).toBe(1_000_010_000n);

    const preview = computeServicePurchasePreviewScaled([
      { key: 1, description: 'Thuê VP', debit_account_code: '642', amount: '10000000', vat_rate: '10' },
      { key: 2, description: 'Internet', debit_account_code: '242', amount: '2000000', vat_rate: '8' },
    ]);
    expect(preview.subtotalScaled).toBe(120_000_000_000n);
    expect(preview.vatScaled).toBe(11_600_000_000n);
    expect(preview.grandTotalScaled).toBe(131_600_000_000n);
  });

  it('maps parsed XML e-invoice lines to ServicePurchaseLineDraft', () => {
    const mapped = mapParsedEInvoiceToServiceLines({
      mode: 'INPUT',
      invoice_serial: '1C26TAA',
      invoice_no: '0000123',
      invoice_date: '2026-12-30',
      currency_code: 'VND',
      seller: { tax_code: '0101234567', name: 'Cty DV', address: 'HN' },
      buyer: { tax_code: '0300000127', name: 'Buyer', address: 'HCM' },
      partner_matched: true,
      matched_partner_id: 5,
      matched_partner_name: 'Cty DV',
      duplicate_voucher_id: null,
      duplicate_voucher_number: null,
      lines: [
        {
          line_no: 1,
          item_name: 'Phí kiểm toán',
          uom: 'Gói',
          qty: '1',
          unit_price: '15000000',
          vat_rate: '0.08',
          net_amount: '15000000',
          vat_amount: '1200000',
        },
      ],
      total_net: '15000000',
      total_vat: '1200000',
      total_gross: '16200000',
    });
    expect(mapped).toHaveLength(1);
    expect(mapped[0]?.description).toBe('Phí kiểm toán');
    expect(mapped[0]?.vat_rate).toBe('8');
    expect(mapped[0]?.amount).toBe('15000000');
    expect(mapped[0]?.vat_override).toBe('1200000');
  });

  it('renders 3 tabs, payment modes, closed period warning, and masterDataError alert', () => {
    mockedUseQuery.mockReturnValue({ data: [], isLoading: false } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <ServicePurchaseFormPage
        periods={[{ period_code: '2026-12', start_date: '2026-01-01', end_date: '2099-12-31', is_closed: true }]}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(html).toContain('Lập Chứng từ Mua dịch vụ');
    expect(html).toContain('Chưa thanh toán (331)');
    expect(html).toContain('Tiền mặt (1111)');
    expect(html).toContain('Ngân hàng (1121)');
    expect(html).toContain('1. Hạch toán dịch vụ');
    expect(html).toContain('2. Hóa đơn GTGT &amp; XML HĐĐT');
    expect(html).toContain('3. Diễn giải &amp; Tham chiếu');
    expect(html).toContain('đã khóa');

    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('SVC_SUPPLIER_ERR'),
    } as unknown as ReturnType<typeof useQuery>);
    const errHtml = renderToStaticMarkup(<ServicePurchaseFormPage onCancel={vi.fn()} onSaved={vi.fn()} />);
    expect(errHtml).toContain('Không tải được danh mục NCC / Tài khoản: SVC_SUPPLIER_ERR');
  });
});

describe('ServiceSaleFormPage', () => {
  it('computes exact BigInt service sale totals without float drift', () => {
    const preview = computeServiceSalePreviewScaled([
      { key: 1, description: 'Tư vấn ERP', credit_account_code: '5113', amount: '20000000', vat_rate: '10' },
      { key: 2, description: 'Bảo trì', credit_account_code: '5113', amount: '5000000', vat_rate: 'KCT' },
    ]);
    expect(preview.subtotalScaled).toBe(250_000_000_000n);
    expect(preview.vatScaled).toBe(20_000_000_000n);
    expect(preview.grandTotalScaled).toBe(270_000_000_000n);
  });

  it('maps parsed OUTPUT XML e-invoice lines to ServiceSaleLineDraft', () => {
    const mapped = mapParsedEInvoiceToServiceSaleLines({
      mode: 'OUTPUT',
      invoice_serial: '1C26TAA',
      invoice_no: '0000045',
      invoice_date: '2026-12-30',
      currency_code: 'VND',
      seller: { tax_code: '0300000128', name: 'Seller', address: 'HCM' },
      buyer: { tax_code: '0109997777', name: 'Buyer', address: 'HN' },
      partner_matched: true,
      matched_partner_id: 8,
      matched_partner_name: 'Buyer',
      duplicate_voucher_id: null,
      duplicate_voucher_number: null,
      lines: [
        {
          line_no: 1,
          item_name: 'Tư vấn triển khai',
          uom: 'Gói',
          qty: '1',
          unit_price: '20000000',
          vat_rate: '0.10',
          net_amount: '20000000',
          vat_amount: '2000000',
        },
      ],
      total_net: '20000000',
      total_vat: '2000000',
      total_gross: '22000000',
    });
    expect(mapped).toHaveLength(1);
    expect(mapped[0]?.credit_account_code).toBe('5113');
    expect(mapped[0]?.vat_rate).toBe('10');
    expect(mapped[0]?.vat_override).toBe('2000000');
  });

  it('renders 3 tabs, collection modes, closed period warning, and masterDataError alert', () => {
    mockedUseQuery.mockReturnValue({ data: [], isLoading: false } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <ServiceSaleFormPage
        periods={[{ period_code: '2026-12', start_date: '2026-01-01', end_date: '2099-12-31', is_closed: true }]}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(html).toContain('Lập Chứng từ Bán dịch vụ');
    expect(html).toContain('Chưa thu tiền (131)');
    expect(html).toContain('Tiền mặt (1111)');
    expect(html).toContain('Ngân hàng (1121)');
    expect(html).toContain('1. Hạch toán doanh thu');
    expect(html).toContain('2. Hóa đơn GTGT &amp; XML HĐĐT');
    expect(html).toContain('3. Diễn giải &amp; Tham chiếu');
    expect(html).toContain('đã khóa');

    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('SVC_CUST_ERR'),
    } as unknown as ReturnType<typeof useQuery>);
    const errHtml = renderToStaticMarkup(<ServiceSaleFormPage onCancel={vi.fn()} onSaved={vi.fn()} />);
    expect(errHtml).toContain('Không tải được danh mục KH / Tài khoản: SVC_CUST_ERR');
  });
});
