import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import {
  PurchaseFormPage,
  computePurchaseLinesPreviewScaled,
  computePurchasePreviewScaled,
} from './PurchaseFormPage';
import { PurchaseListPage } from './PurchaseListPage';
import { PurchaseReturnFormPage, computePurchaseReturnPreviewScaled } from './PurchaseReturnFormPage';
import { SalesFormPage, computeSalePreviewScaled } from './SalesFormPage';
import { SalesListPage } from './SalesListPage';
import { SalesReturnFormPage, computeSalesReturnPreviewScaled } from './SalesReturnFormPage';
import { InventoryListPage } from '../inventory/InventoryListPage';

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

    const html = renderToStaticMarkup(<SalesFormPage onCancel={vi.fn()} onSaved={vi.fn()} />);
    expect(html).toContain('INSUFFICIENT_STOCK');
    expect(html).toContain('Nhập HĐĐT XML');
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
  });
});
