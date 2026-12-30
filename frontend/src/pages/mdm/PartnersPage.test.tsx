import { describe, expect, it, vi, beforeEach } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { PartnersPage } from './PartnersPage';

const useQueryMock = vi.fn();

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useQuery: (...args: unknown[]) => useQueryMock(args[0]),
    useMutation: () => ({ mutate: vi.fn(), isPending: false }),
  };
});

function renderPage() {
  const qc = new QueryClient();
  return renderToStaticMarkup(
    <QueryClientProvider client={qc}>
      <PartnersPage />
    </QueryClientProvider>,
  );
}

describe('PartnersPage D-03 split & KPI behavioral states', () => {
  beforeEach(() => {
    useQueryMock.mockReset();
  });

  it('renders separate Customers (131) and Suppliers (331) tabs, KPIs, and live balances without sample fallback', () => {
    useQueryMock.mockImplementation((opts: { queryKey: unknown[] }) => {
      const k = opts.queryKey.join(':');
      if (k === 'mdm:customers') {
        return {
          isLoading: false,
          isError: false,
          data: [
            {
              id: 1,
              code: 'KH001',
              name: 'Cong ty Khach Hang A',
              tax_code: '0301111111',
              province: 'Thành phố Hồ Chí Minh',
              email: 'hd@kha.vn',
            },
          ],
        };
      }
      if (k === 'mdm:suppliers') {
        return {
          isLoading: false,
          isError: false,
          data: [{ id: 2, code: 'NCC001', name: 'Cong ty NCC B', tax_code: '0302222222' }],
        };
      }
      if (k === 'treasury:ar-ap-summary') {
        return {
          isLoading: false,
          isError: false,
          data: {
            ar: [
              { id: 1, code: 'KH001', name: 'Cong ty Khach Hang A', tax_code: '0301111111', balance: '25000000' },
              { id: 3, code: 'KH002', name: 'Khach Ung Truoc', tax_code: null, balance: '-5000000' },
            ],
            ap: [],
          },
        };
      }
      return { isLoading: false, isError: false, data: undefined };
    });

    const html = renderPage();
    expect(html).toContain('Khách hàng (TK 131)');
    expect(html).toContain('Nhà cung cấp (TK 331)');
    expect(html).toContain('Cong ty Khach Hang A');
    expect(html).toContain('Thành phố Hồ Chí Minh');
    expect(html).toContain('hd@kha.vn');
    expect(html).toContain('Sửa');
    expect(html).toContain('Tổng dư nợ (131)');
    expect(html).toContain('25.000.000');
    expect(html).not.toContain('Tất cả');
    expect(html).not.toContain('An Bình');
  });

  it('renders error alert when customer or summary query fails', () => {
    useQueryMock.mockImplementation((opts: { queryKey: unknown[] }) => {
      const k = opts.queryKey.join(':');
      if (k === 'mdm:customers') {
        return {
          isLoading: false,
          isError: true,
          error: new Error('HTTP 500'),
          data: undefined,
        };
      }
      if (k === 'treasury:ar-ap-summary') {
        return {
          isLoading: false,
          isError: true,
          error: new Error('SUMMARY_ERR'),
          data: undefined,
        };
      }
      return { isLoading: false, isError: false, data: [] };
    });
    const html = renderPage();
    expect(html).toContain('HTTP 500');
    expect(html).toContain('SUMMARY_ERR');
  });

  it('renders loading and empty states cleanly', () => {
    useQueryMock.mockImplementation((opts: { queryKey: unknown[] }) => {
      if (opts.queryKey.join(':') === 'mdm:customers') {
        return { isLoading: true, isError: false, data: undefined };
      }
      return { isLoading: false, isError: false, data: undefined };
    });
    expect(renderPage()).toContain('ant-spin');

    useQueryMock.mockReturnValue({ isLoading: false, isError: false, data: [] });
    expect(renderPage()).toContain('Tổng khách hàng');
  });
});
