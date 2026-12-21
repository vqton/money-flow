import { describe, expect, it, vi, beforeEach } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { PartnersPage } from './PartnersPage';

const useQueryMock = vi.fn();

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useQuery: (...args: unknown[]) => useQueryMock(...args),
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

describe('PartnersPage D-03 split behavioral states', () => {
  beforeEach(() => {
    useQueryMock.mockReset();
  });

  it('renders separate Customers (131) and Suppliers (331) tabs and data without sample fallback', () => {
    useQueryMock
      .mockReturnValueOnce({
        isLoading: false,
        isError: false,
        data: [{ id: 1, code: 'KH001', name: 'Cong ty Khach Hang A', tax_code: '0301111111' }],
      })
      .mockReturnValueOnce({
        isLoading: false,
        isError: false,
        data: [{ id: 2, code: 'NCC001', name: 'Cong ty NCC B', tax_code: '0302222222' }],
      });
    const html = renderPage();
    expect(html).toContain('Khách hàng (TK 131)');
    expect(html).toContain('Nhà cung cấp (TK 331)');
    expect(html).toContain('Cong ty Khach Hang A');
    expect(html).not.toContain('Tất cả');
    expect(html).not.toContain('An Bình');
  });

  it('renders error alert when customer query fails', () => {
    useQueryMock
      .mockReturnValueOnce({
        isLoading: false,
        isError: true,
        error: new Error('HTTP 500'),
        data: undefined,
      })
      .mockReturnValueOnce({ isLoading: false, isError: false, data: [] });
    const html = renderPage();
    expect(html).toContain('Không tải được danh sách khách hàng');
    expect(html).toContain('HTTP 500');
  });
});
