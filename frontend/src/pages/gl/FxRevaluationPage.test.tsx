import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { FxRevaluationPage } from './FxRevaluationPage';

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

describe('FxRevaluationPage', () => {
  it('renders loading state', () => {
    useQueryMock.mockReturnValue({ isLoading: true, isError: false, data: undefined });
    const html = renderToStaticMarkup(<FxRevaluationPage activePeriod="2026-03" />);
    expect(html).toContain('Tỷ giá');
  });

  it('renders error Alert without sample fallback', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('FX_LOAD_FAILED'),
      data: undefined,
    });
    const html = renderToStaticMarkup(<FxRevaluationPage activePeriod="2026-03" />);
    expect(html).toContain('FX_LOAD_FAILED');
  });

  it('renders exchange rates and revaluation action', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: false,
      data: [{ id: 1, currency_code: 'USD', rate_date: '2026-03-31', rate: '25450' }],
    });
    const html = renderToStaticMarkup(<FxRevaluationPage activePeriod="2026-03" />);
    expect(html).toContain('USD');
    expect(html).toContain('25.450');
    expect(html).toContain('Đánh giá lại CLTG kỳ 2026-03');
  });

  it('normalizes MM/YYYY period and disables submit when period is empty', () => {
    useQueryMock.mockReturnValue({ isLoading: false, isError: false, data: [] });
    const normalized = renderToStaticMarkup(<FxRevaluationPage activePeriod="03/2026" />);
    expect(normalized).toContain('Đánh giá lại CLTG kỳ 2026-03');

    const empty = renderToStaticMarkup(<FxRevaluationPage activePeriod="" />);
    expect(empty).toContain('disabled=""');
  });
});
