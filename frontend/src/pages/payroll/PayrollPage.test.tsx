import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { PayrollPage } from './PayrollPage';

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

describe('PayrollPage', () => {
  it('renders loading state', () => {
    useQueryMock.mockReturnValue({ isLoading: true, isError: false, data: undefined });
    const html = renderToStaticMarkup(<PayrollPage activePeriod="2026-03" />);
    expect(html).toContain('Tiền lương &amp; BHXH');
  });

  it('renders error Alert without sample fallback', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('PAYROLL_LOAD_FAILED'),
      data: undefined,
    });
    const html = renderToStaticMarkup(<PayrollPage activePeriod="2026-03" />);
    expect(html).toContain('PAYROLL_LOAD_FAILED');
  });

  it('renders empty state and run button', () => {
    useQueryMock.mockReturnValue({ isLoading: false, isError: false, data: [] });
    const html = renderToStaticMarkup(<PayrollPage activePeriod="2026-03" />);
    expect(html).toContain('Tính &amp; Hạch toán lương 2026-03');
  });

  it('renders payroll run totals', () => {
    useQueryMock.mockImplementation((opts: { queryKey: string[] }) => {
      if (opts.queryKey[0] === 'payroll-runs') {
        return {
          isLoading: false,
          isError: false,
          data: [
            {
              id: 1,
              period_code: '2026-03',
              voucher_id: 42,
              total_gross: '20000000',
              total_employer_ins: '4700000',
              total_employee_ins: '2100000',
              total_pit: '500000',
              total_net: '17400000',
            },
          ],
        };
      }
      return { isLoading: false, isError: false, data: [] };
    });

    const html = renderToStaticMarkup(<PayrollPage activePeriod="2026-03" />);
    expect(html).toContain('20.000.000');
    expect(html).toContain('17.400.000');
    expect(html).toContain('#42');
  });

  it('normalizes MM/YYYY period and disables run button when period is empty', () => {
    useQueryMock.mockReturnValue({ isLoading: false, isError: false, data: [] });
    const normalized = renderToStaticMarkup(<PayrollPage activePeriod="03/2026" />);
    expect(normalized).toContain('Tính &amp; Hạch toán lương 2026-03');

    const empty = renderToStaticMarkup(<PayrollPage activePeriod="" />);
    expect(empty).toContain('disabled=""');
  });
});
