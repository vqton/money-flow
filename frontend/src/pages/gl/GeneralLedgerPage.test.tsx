import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { GeneralLedgerPage } from './GeneralLedgerPage';

const mockUseQuery = vi.fn();

vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => mockUseQuery(opts),
}));

describe('GeneralLedgerPage', () => {
  it('renders populated GL rows and account options', () => {
    mockUseQuery.mockImplementation((opts: { queryKey: string[] }) => {
      if (opts.queryKey[0] === 'accounting-accounts') {
        return {
          isLoading: false,
          isError: false,
          data: [{ account_code: '1111', name_vi: 'Tiền Việt Nam', normal_balance: 'DEBIT', is_active: true }],
        };
      }
      return {
        isLoading: false,
        isError: false,
        data: {
          from_date: '2026-09-01',
          to_date: '2026-09-30',
          account_code: '1111',
          opening_debit: '0',
          opening_credit: '0',
          period_debit: '300000000',
          period_credit: '0',
          closing_debit: '300000000',
          closing_credit: '0',
          entries: [
            {
              voucher_id: 1,
              voucher_number: 'JV-202609-000001',
              posting_date: '2026-09-01',
              period_code: '2026-09',
              description: 'Góp vốn tiền mặt',
              account_code: '1111',
              account_name: 'Tiền Việt Nam',
              debit: '300000000',
              credit: '0',
              status: 'POSTED',
            },
          ],
        },
      };
    });

    const html = renderToStaticMarkup(<GeneralLedgerPage />);
    expect(html).toContain('JV-202609-000001');
    expect(html).toContain('Góp vốn tiền mặt');
  });

  it('renders error alert when GL query fails', () => {
    mockUseQuery.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('GL load failed'),
    });
    const html = renderToStaticMarkup(<GeneralLedgerPage />);
    expect(html).toContain('Không tải được');
  });
});
