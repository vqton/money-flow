import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { VoucherListPage } from './VoucherListPage';

const useQueryMock = vi.fn();
vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => useQueryMock(opts),
}));

describe('VoucherListPage', () => {
  it('renders error Alert without fallback', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('VOUCHER_LIST_FAILED'),
      data: undefined,
    });
    const html = renderToStaticMarkup(
      <VoucherListPage onCreateNew={vi.fn()} onViewDetail={vi.fn()} />,
    );
    expect(html).toContain('VOUCHER_LIST_FAILED');
  });

  it('renders paginated voucher rows', () => {
    useQueryMock.mockReturnValue({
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
    });
    const html = renderToStaticMarkup(
      <VoucherListPage onCreateNew={vi.fn()} onViewDetail={vi.fn()} />,
    );
    expect(html).toContain('JV-202612-000001');
    expect(html).toContain('Bút toán mẫu');
    expect(html).toContain('ant-pagination');
  });
});
