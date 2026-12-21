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

  it('renders server trial balance rows', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: false,
      data: [{ account_code: '1111', total_debit: '5000000', total_credit: '2000000' }],
    });
    const html = renderToStaticMarkup(<TrialBalancePage activePeriod="2026-12" />);
    expect(html).toContain('1111');
    expect(html).toContain('5.000.000');
    expect(html).toContain('2.000.000');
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
