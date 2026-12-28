import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { AssetsPrepaidPage } from './AssetsPrepaidPage';

const useQueryMock = vi.fn();
const useMutationMock = vi.fn(() => ({
  mutate: vi.fn(),
  isPending: false,
  isError: false,
  error: null,
  data: undefined,
}));

vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => useQueryMock(opts),
  useMutation: () => useMutationMock(),
  useQueryClient: () => ({ invalidateQueries: vi.fn() }),
}));

describe('AssetsPrepaidPage', () => {
  it('renders loading state', () => {
    useQueryMock.mockReturnValue({ isLoading: true, isError: false, data: undefined });
    const html = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="2026-03" />);
    expect(html).toContain('Tài sản cố định');
  });

  it('renders error Alert without sample fallback', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('ASSET_LOAD_FAILED'),
      data: undefined,
    });
    const html = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="2026-03" />);
    expect(html).toContain('ASSET_LOAD_FAILED');
  });

  it('renders empty state when no assets exist', () => {
    useQueryMock.mockReturnValue({ isLoading: false, isError: false, data: [] });
    const html = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="2026-03" />);
    expect(html).toContain('Chạy khấu hao kỳ 2026-03');
  });

  it('renders fixed asset rows and remaining NBV', () => {
    useQueryMock.mockImplementation((opts: { queryKey: string[] }) => {
      if (opts.queryKey[0] === 'fixed-assets') {
        return {
          isLoading: false,
          isError: false,
          data: [
            {
              id: 1,
              code: 'TSCD-01',
              name: 'Máy chủ Dell',
              asset_account: '211',
              accum_account: '214',
              expense_account: '642',
              original_cost: '36000000',
              accumulated_depreciation: '1000000',
              remaining_nbv: '35000000',
              useful_life_months: 36,
              start_date: '2026-01-01',
              is_active: true,
            },
          ],
        };
      }
      return { isLoading: false, isError: false, data: [] };
    });

    const html = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="2026-03" />);
    expect(html).toContain('TSCD-01');
    expect(html).toContain('Máy chủ Dell');
    expect(html).toContain('35.000.000');
  });

  it('normalizes MM/YYYY period and disables run button when period is empty', () => {
    useQueryMock.mockReturnValue({ isLoading: false, isError: false, data: [] });
    const normalized = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="03/2026" />);
    expect(normalized).toContain('Chạy khấu hao kỳ 2026-03');

    const empty = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="" />);
    expect(empty).toContain('disabled=""');
  });
});
