import { describe, expect, it, vi, beforeEach } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { ChartOfAccountsPage } from './ChartOfAccountsPage';

const mockUseQuery = vi.fn();
const mockUseMutation = vi.fn();

vi.mock('@tanstack/react-query', () => ({
  useQuery: (...args: unknown[]) => mockUseQuery(...args),
  useMutation: (...args: unknown[]) => mockUseMutation(...args),
  useQueryClient: () => ({ invalidateQueries: vi.fn() }),
}));

describe('ChartOfAccountsPage DOM behavior', () => {
  beforeEach(() => {
    mockUseQuery.mockReset();
    mockUseMutation.mockReset();
    mockUseMutation.mockReturnValue({ mutate: vi.fn(), isPending: false });
  });

  it('renders loading state while fetching accounts', () => {
    mockUseQuery.mockImplementation((opts: { queryKey: unknown[] }) => {
      if (opts.queryKey[1] === 'accounts') {
        return { data: [], isLoading: true, isError: false, error: null };
      }
      return { data: undefined, isLoading: false, isError: false, error: null };
    });

    const html = renderToStaticMarkup(<ChartOfAccountsPage />);
    expect(html).toContain('Hệ thống Tài khoản');
    expect(html).toContain('ant-spin');
  });

  it('renders FAST Business hierarchy flags, regime badge, and chief accountant actions', () => {
    mockUseQuery.mockImplementation((opts: { queryKey: unknown[] }) => {
      const k = opts.queryKey.join(':');
      if (k === 'accounting:accounts') {
        return {
          isLoading: false,
          isError: false,
          error: null,
          data: [
            {
              account_code: '111',
              name_vi: 'Tiền mặt',
              name_en: 'Cash on hand',
              normal_balance: 'DEBIT',
              parent_code: null,
              account_level: 1,
              is_detail: false,
              is_debt_account: false,
              is_fx_tracked: false,
              is_system: true,
              is_active: true,
            },
            {
              account_code: '1111',
              name_vi: 'Tiền Việt Nam',
              name_en: 'Cash in VND',
              normal_balance: 'DEBIT',
              parent_code: '111',
              account_level: 2,
              is_detail: true,
              is_debt_account: false,
              is_fx_tracked: false,
              is_system: true,
              is_active: true,
            },
          ],
        };
      }
      if (k === 'accounting:company') {
        return { data: { regime_code: 'TT99_2025' }, isLoading: false, isError: false, error: null };
      }
      if (k === 'auth:me') {
        return { data: { role: 'CHIEF_ACCOUNTANT' }, isLoading: false, isError: false, error: null };
      }
      return { data: undefined, isLoading: false, isError: false, error: null };
    });

    const html = renderToStaticMarkup(<ChartOfAccountsPage />);
    expect(html).toContain('TT99/2025');
    expect(html).toContain('111');
    expect(html).toContain('Tiền mặt');
    expect(html).toContain('Tổng hợp');
    expect(html).toContain('Nạp DM chuẩn');
    expect(html).toContain('Thêm mới');
  });

  it('renders error alert when accounts query fails', () => {
    mockUseQuery.mockImplementation((opts: { queryKey: unknown[] }) => {
      if (opts.queryKey[1] === 'accounts') {
        return {
          data: [],
          isLoading: false,
          isError: true,
          error: new Error('500 Internal Error'),
        };
      }
      return { data: undefined, isLoading: false, isError: false, error: null };
    });

    const html = renderToStaticMarkup(<ChartOfAccountsPage />);
    expect(html).toContain('Không tải được hệ thống tài khoản');
    expect(html).toContain('500 Internal Error');
  });

  it('renders empty state and hides mutation actions for ACCOUNTANT role', () => {
    mockUseQuery.mockImplementation((opts: { queryKey: unknown[] }) => {
      const k = opts.queryKey.join(':');
      if (k === 'accounting:accounts') {
        return { data: [], isLoading: false, isError: false, error: null };
      }
      if (k === 'auth:me') {
        return { data: { role: 'ACCOUNTANT' }, isLoading: false, isError: false, error: null };
      }
      return { data: undefined, isLoading: false, isError: false, error: null };
    });

    const html = renderToStaticMarkup(<ChartOfAccountsPage />);
    expect(html).toContain('0 tài khoản');
    expect(html).not.toContain('Nạp DM chuẩn');
    expect(html).not.toContain('Thêm mới');
  });
});
