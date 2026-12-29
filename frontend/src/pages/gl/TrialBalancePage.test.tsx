import { describe, expect, it, vi, beforeEach } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { TrialBalancePage } from './TrialBalancePage';

const useQueryMock = vi.fn();

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useQuery: (...args: unknown[]) => useQueryMock(...args),
  };
});

describe('TrialBalancePage behavioral states', () => {
  beforeEach(() => {
    useQueryMock.mockReset();
  });

  it('renders server trial balance rows with F01-DNN badge and Tổng cộng equilibrium', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: false,
      isFetching: false,
      refetch: vi.fn(),
      data: [
        { account_code: '1121', total_debit: '5000000', total_credit: '2000000' },
        { account_code: '4111', total_debit: '0', total_credit: '3000000' },
      ],
    });
    const html = renderToStaticMarkup(<TrialBalancePage activePeriod="2026-12" regimeCode="TT133_2016" />);
    expect(html).toContain('F01-DNN');
    expect(html).toContain('1121');
    expect(html).toContain('5.000.000');
    expect(html).toContain('Tổng cộng');
    expect(html).toContain('Cân đối Nợ = Có');
  });

  it('renders loading, empty, unbalanced, and TT99_2025 badge states', () => {
    useQueryMock.mockReturnValue({
      isLoading: true,
      isError: false,
      isFetching: false,
      refetch: vi.fn(),
      data: undefined,
    });
    const loadingHtml = renderToStaticMarkup(<TrialBalancePage activePeriod="2026-12" />);
    expect(loadingHtml).toContain('ant-spin');
    expect(loadingHtml).toContain('CĐTK · TT99/2025');

    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: false,
      isFetching: false,
      refetch: vi.fn(),
      data: [],
    });
    const emptyHtml = renderToStaticMarkup(<TrialBalancePage activePeriod="2026-12" />);
    expect(emptyHtml).not.toContain('Tổng cộng');
    expect(emptyHtml).not.toContain('Cân đối Nợ = Có');

    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: false,
      isFetching: false,
      refetch: vi.fn(),
      data: [{ account_code: '1111', total_debit: '5000000', total_credit: '2000000' }],
    });
    const unbalancedHtml = renderToStaticMarkup(<TrialBalancePage activePeriod="2026-12" />);
    expect(unbalancedHtml).toContain('Lệch Nợ ≠ Có');
  });

  it('renders error alert on API failure', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('Network error'),
      data: undefined,
    });
    const html = renderToStaticMarkup(<TrialBalancePage activePeriod="2026-12" />);
    expect(html).toContain('Không tải được Bảng cân đối tài khoản');
  });
});
