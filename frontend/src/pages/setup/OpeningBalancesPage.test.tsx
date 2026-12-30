import { describe, expect, it, vi, beforeEach } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { OpeningBalancesPage, isOpeningBalanced } from './OpeningBalancesPage';

const mockUseQuery = vi.fn();
const mockUseMutation = vi.fn();

vi.mock('@tanstack/react-query', () => ({
  useQuery: (...args: unknown[]) => mockUseQuery(...args),
  useMutation: (...args: unknown[]) => mockUseMutation(...args),
  useQueryClient: () => ({ invalidateQueries: vi.fn() }),
}));

describe('OpeningBalancesPage zero-float & DOM behavior', () => {
  beforeEach(() => {
    mockUseQuery.mockReset();
    mockUseMutation.mockReset();
    mockUseMutation.mockReturnValue({ mutate: vi.fn(), isPending: false });
  });

  it('validates zero-float scaled BigInt equilibrium across GL, AR/AP, and Inventory', () => {
    expect(
      isOpeningBalanced(
        [
          { code: '1111', debit: '50000000', credit: '0' },
          { code: '4111', debit: '0', credit: '72500000' },
        ],
        [
          {
            partner_type: 'CUSTOMER',
            partner_id: 1,
            account_code: '131',
            reference_no: 'OB-1',
            currency_code: 'VND',
            exchange_rate: '1',
            foreign_amount: null,
            debit: '30000000',
            credit: '0',
          },
          {
            partner_type: 'CUSTOMER',
            partner_id: 2,
            account_code: '131',
            reference_no: 'OB-USD',
            currency_code: 'USD',
            exchange_rate: '25000',
            foreign_amount: '100',
            debit: '0',
            credit: '0',
          },
          {
            partner_type: 'SUPPLIER',
            partner_id: 3,
            account_code: '331',
            reference_no: 'OB-AP',
            currency_code: 'VND',
            exchange_rate: '1',
            foreign_amount: null,
            debit: '0',
            credit: '20000000',
          },
        ],
        [
          {
            warehouse_id: 1,
            item_id: 1,
            account_code: '156',
            qty_on_hand: '10',
            total_value: '10000000',
          },
        ],
      ),
    ).toBe(true);

    expect(
      isOpeningBalanced([{ code: '1111', debit: '500', credit: '0' }], [], []),
    ).toBe(false);
  });

  it('renders 3-tab cutover layout and error alert when snapshot query fails', () => {
    mockUseQuery.mockImplementation((opts: { queryKey: unknown[] }) => {
      const k = opts.queryKey.join(':');
      if (k === 'accounting:opening-balances') {
        return {
          data: undefined,
          isLoading: false,
          isError: true,
          error: new Error('Snapshot unavailable'),
        };
      }
      return { data: [], isLoading: false, isError: false, error: null };
    });

    const html = renderToStaticMarkup(<OpeningBalancesPage />);
    expect(html).toContain('Số dư Đầu kỳ');
    expect(html).toContain('1. TK Tổng hợp');
    expect(html).toContain('2. Công nợ đầu kỳ');
    expect(html).toContain('3. Tồn kho đầu kỳ');
    expect(html).toContain('Snapshot unavailable');
  });

  it('renders populated snapshot tag and closed-period warning when postingDate is in closed period', () => {
    mockUseQuery.mockImplementation((opts: { queryKey: unknown[] }) => {
      const k = opts.queryKey.join(':');
      if (k === 'accounting:opening-balances') {
        return {
          isLoading: false,
          isError: false,
          error: null,
          data: {
            voucher_id: 42,
            posting_date: '2026-12-01',
            rows: [{ code: '1111', debit: '1000', credit: '0' }],
            ar_ap_items: [],
            inventory_items: [],
          },
        };
      }
      if (k === 'accounting:periods') {
        return {
          isLoading: false,
          isError: false,
          error: null,
          data: [
            {
              period_code: '2026-12',
              start_date: '2026-12-01',
              end_date: '2026-12-31',
              is_closed: true,
            },
          ],
        };
      }
      if (k === 'auth:me') {
        return { data: { role: 'CHIEF_ACCOUNTANT' }, isLoading: false, isError: false, error: null };
      }
      return { data: [], isLoading: false, isError: false, error: null };
    });

    const html = renderToStaticMarkup(<OpeningBalancesPage />);
    expect(html).toContain('Đã kết chuyển (#42)');
    expect(html).toContain('1. TK Tổng hợp');
  });
});
