import { describe, expect, it, vi, beforeEach } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { VoucherListPage } from './VoucherListPage';

const useQueryMock = vi.fn();
vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => useQueryMock(opts),
}));

describe('VoucherListPage Master-Detail', () => {
  beforeEach(() => {
    useQueryMock.mockReset();
  });

  it('renders error Alert without fallback', () => {
    useQueryMock.mockImplementation((opts: { queryKey: unknown[] }) => {
      if (opts.queryKey[1] === 'vouchers') {
        return {
          isLoading: false,
          isError: true,
          error: new Error('VOUCHER_LIST_FAILED'),
          data: undefined,
        };
      }
      return { isLoading: false, isError: false, data: undefined };
    });

    const html = renderToStaticMarkup(
      <VoucherListPage onCreateNew={vi.fn()} onViewDetail={vi.fn()} />,
    );
    expect(html).toContain('VOUCHER_LIST_FAILED');
  });

  it('renders paginated Master Grid, KPI strip, and 3-tab Bottom Detail Panel', () => {
    useQueryMock.mockImplementation((opts: { queryKey: unknown[] }) => {
      const k = opts.queryKey[1];
      if (k === 'vouchers') {
        return {
          isLoading: false,
          isError: false,
          data: {
            items: [
              {
                id: 1,
                voucher_number: 'JV-202612-000001',
                posting_date: '2026-12-15',
                period_code: '2026-12',
                description: 'Bút toán mẫu',
                status: 'POSTED',
              },
            ],
            total: 120,
          },
        };
      }
      if (k === 'voucher-detail') {
        return {
          isLoading: false,
          isError: false,
          data: {
            id: 1,
            voucher_number: 'JV-202612-000001',
            posting_date: '2026-12-15',
            period_code: '2026-12',
            description: 'Bút toán mẫu',
            status: 'POSTED',
            correction_type: null,
            reversal_of_voucher_id: null,
            invoice_serial: '1C26TAA',
            invoice_no: '0000999',
            invoice_date: '2026-12-15',
            partner_tax_code: '0301234567',
            total_amount: '5500000',
            lines: [
              {
                line_no: 1,
                account_code: '642',
                account_name: 'Chi phí quản lý doanh nghiệp',
                debit: '5500000',
                credit: '0',
              },
              {
                line_no: 2,
                account_code: '331',
                account_name: 'Phải trả cho người bán',
                debit: '0',
                credit: '5500000',
              },
            ],
          },
        };
      }
      return { isLoading: false, isError: false, data: undefined };
    });

    const html = renderToStaticMarkup(
      <VoucherListPage onCreateNew={vi.fn()} onViewDetail={vi.fn()} />,
    );
    expect(html).toContain('JV-202612-000001');
    expect(html).toContain('Bút toán mẫu');
    expect(html).toContain('ant-pagination');
    expect(html).toContain('Chi tiết chứng từ: JV-202612-000001');
    expect(html).toContain('1. Hạch toán Nợ / Có (2)');
    expect(html).toContain('2. Hóa đơn GTGT (0000999)');
    expect(html).toContain('3. Thông tin khác / Đảo');
    expect(html).toContain('Chi phí quản lý doanh nghiệp');
  });

  it('renders loading, empty, and detailQuery error Alert states', () => {
    useQueryMock.mockImplementation((opts: { queryKey: unknown[] }) => {
      if (opts.queryKey[1] === 'vouchers') {
        return { isLoading: true, isError: false, data: undefined };
      }
      return { isLoading: false, isError: false, data: undefined };
    });
    const loadingHtml = renderToStaticMarkup(
      <VoucherListPage onCreateNew={vi.fn()} onViewDetail={vi.fn()} />,
    );
    expect(loadingHtml).toContain('ant-spin');

    useQueryMock.mockImplementation((opts: { queryKey: unknown[] }) => {
      if (opts.queryKey[1] === 'vouchers') {
        return { isLoading: false, isError: false, data: { items: [], total: 0 } };
      }
      return { isLoading: false, isError: false, data: undefined };
    });
    const emptyHtml = renderToStaticMarkup(
      <VoucherListPage onCreateNew={vi.fn()} onViewDetail={vi.fn()} />,
    );
    expect(emptyHtml).toContain('Chọn một chứng từ ở bảng trên để xem hạch toán');

    useQueryMock.mockImplementation((opts: { queryKey: unknown[] }) => {
      if (opts.queryKey[1] === 'vouchers') {
        return {
          isLoading: false,
          isError: false,
          data: {
            items: [
              {
                id: 1,
                voucher_number: 'JV-202612-000001',
                posting_date: '2026-12-15',
                period_code: '2026-12',
                description: 'Bút toán mẫu',
                status: 'POSTED',
              },
            ],
            total: 1,
          },
        };
      }
      return { isLoading: false, isError: true, error: new Error('DETAIL_FAILED'), data: undefined };
    });
    const detailErrHtml = renderToStaticMarkup(
      <VoucherListPage onCreateNew={vi.fn()} onViewDetail={vi.fn()} />,
    );
    expect(detailErrHtml).toContain('Không tải được chi tiết chứng từ: DETAIL_FAILED');
  });
});
