import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useQuery } from '@tanstack/react-query';
import { FinancialStatementsPage } from './FinancialStatementsPage';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return { ...actual, useQuery: vi.fn() };
});

const mockedUseQuery = vi.mocked(useQuery);

describe('FinancialStatementsPage behavioral states', () => {
  it('renders loading state', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: true,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" />);
    expect(html).toContain('ant-spin');
  });

  it('renders balanced B 01-DN values formatted from Decimal strings', () => {
    mockedUseQuery.mockImplementation((opts) => {
      const key = (opts as { queryKey: string[] }).queryKey;
      if (key[1] === 'balance-sheet') {
        return {
          data: {
            as_of: '2026-12-31',
            total_assets: '1000000000.0000',
            total_liabilities: '200000000.0000',
            total_equity: '800000000.0000',
            is_balanced: true,
          },
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      return {
        data: undefined,
        isLoading: false,
        isError: false,
        error: null,
      } as unknown as ReturnType<typeof useQuery>;
    });

    const html = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" />);
    expect(html).toContain('1.000.000.000');
    expect(html).toContain('Cân đối: Tổng Tài sản = Nợ phải trả + Vốn chủ sở hữu');
    expect(html).toContain('Lưu chuyển Tiền tệ (B 03-DN — 2026-12)');
    expect(html).toContain('Thuyết minh BCTC (B 09-DN)');
    expect(html).toContain('Xuất XML HTKK BCTC');
  });

  it('renders unbalanced warning when B 01-DN equilibrium fails', () => {
    mockedUseQuery.mockImplementation((opts) => {
      const key = (opts as { queryKey: string[] }).queryKey;
      if (key[1] === 'balance-sheet') {
        return {
          data: {
            as_of: '2026-12-31',
            total_assets: '1000000000.0000',
            total_liabilities: '200000000.0000',
            total_equity: '700000000.0000',
            is_balanced: false,
          },
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      return {
        data: undefined,
        isLoading: false,
        isError: false,
        error: null,
      } as unknown as ReturnType<typeof useQuery>;
    });

    const html = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" />);
    expect(html).toContain('Cảnh báo mất cân đối');
  });

  it('renders empty state when API returns no balance sheet data', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" />);
    expect(html).toContain('Chưa có số liệu Báo cáo Tình hình Tài chính.');
  });

  it('renders error alert when balance sheet API fails', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('500 Server Error'),
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" />);
    expect(html).toContain('Không tải được B 01-DN: 500 Server Error');
  });
});
