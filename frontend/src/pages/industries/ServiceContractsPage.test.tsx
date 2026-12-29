import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { ServiceContractsPage } from './ServiceContractsPage';

const mockUseQuery = vi.fn();

vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => mockUseQuery(opts),
}));

describe('ServiceContractsPage', () => {
  it('renders service contract rows', () => {
    mockUseQuery.mockReturnValue({
      isLoading: false,
      isError: false,
      data: [
        {
          id: 1,
          code: 'HD-DV-2026-01',
          customer_id: 1,
          title: 'Bảo trì hệ thống',
          contract_value: '120000000',
          status: 'ACTIVE',
        },
      ],
    });
    const html = renderToStaticMarkup(<ServiceContractsPage />);
    expect(html).toContain('HD-DV-2026-01');
    expect(html).toContain('120.000.000');
  });

  it('renders error alert when contracts query fails', () => {
    mockUseQuery.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('Load failed'),
    });
    const html = renderToStaticMarkup(<ServiceContractsPage />);
    expect(html).toContain('Không tải được hợp đồng dịch vụ');
  });
});
