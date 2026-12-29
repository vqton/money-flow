import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { ConstructionProjectsPage } from './ConstructionProjectsPage';

const mockUseQuery = vi.fn();
const mockUseQueries = vi.fn();

vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => mockUseQuery(opts),
  useQueries: (opts: unknown) => mockUseQueries(opts),
}));

describe('ConstructionProjectsPage', () => {
  it('renders project and WIP 154 summary', () => {
    mockUseQuery.mockReturnValue({
      isLoading: false,
      isError: false,
      data: [
        {
          id: 1,
          code: 'DA-2026-01',
          name: 'Thi công hạ tầng',
          contract_value: '500000000',
          status: 'IN_PROGRESS',
        },
      ],
    });
    mockUseQueries.mockReturnValue([
      {
        data: {
          project_id: 1,
          code: 'DA-2026-01',
          name: 'Thi công hạ tầng',
          contract_value: '500000000',
          actual_cost: '50000000',
          variance: '450000000',
          status: 'IN_PROGRESS',
        },
      },
    ]);
    const html = renderToStaticMarkup(<ConstructionProjectsPage />);
    expect(html).toContain('DA-2026-01');
    expect(html).toContain('50.000.000');
  });

  it('renders error alert when projects query fails', () => {
    mockUseQuery.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('Load failed'),
    });
    mockUseQueries.mockReturnValue([]);
    const html = renderToStaticMarkup(<ConstructionProjectsPage />);
    expect(html).toContain('Không tải được danh sách công trình');
  });
});
