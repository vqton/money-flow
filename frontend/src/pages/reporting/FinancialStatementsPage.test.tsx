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

  it('renders TT133/2016 form labels (B01a-DNN and B02-DNN) when regime_code is TT133_2016', () => {
    mockedUseQuery.mockImplementation((opts) => {
      const key = (opts as { queryKey: string[] }).queryKey;
      if (key[1] === 'balance-sheet') {
        return {
          data: {
            regime_code: 'TT133_2016',
            form_code: 'B01a-DNN',
            as_of: '2026-12-31',
            total_assets: '500000000.0000',
            total_liabilities: '100000000.0000',
            total_equity: '400000000.0000',
            is_balanced: true,
            lines: [
              {
                code: '300',
                name_vi: 'TỔNG CỘNG TÀI SẢN',
                opening_amount: '0',
                closing_amount: '500000000.0000',
              },
              {
                code: '500',
                name_vi: 'D. VỐN CHỦ SỞ HỮU',
                opening_amount: '0',
                closing_amount: '400000000.0000',
              },
              {
                code: '600',
                name_vi: 'TỔNG CỘNG NGUỒN VỐN',
                opening_amount: '0',
                closing_amount: '500000000.0000',
              },
            ],
          },
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      if (key[1] === 'income-statement') {
        return {
          data: {
            regime_code: 'TT133_2016',
            form_code: 'B02-DNN',
            period_code: '2026-12',
            revenue: '100000000',
            cogs: '60000000',
            gross_profit: '40000000',
            operating_expenses: '10000000',
            net_profit: '30000000',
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
    expect(html).toContain('B01a-DNN');
    expect(html).toContain('B02-DNN');
    expect(html).toContain('TT133/2016');
  });

  it('renders MISA AMIS 5-column B 01-DN with opening/closing amounts, negative parens, and toolbar', () => {
    mockedUseQuery.mockImplementation((opts) => {
      const key = (opts as { queryKey: string[] }).queryKey;
      if (key[1] === 'balance-sheet') {
        return {
          data: {
            regime_code: 'TT99_2025',
            form_code: 'B 01-DN',
            as_of: '2026-12-31',
            fiscal_year_start: '2026-01-01',
            total_assets: '3531000000.0000',
            total_liabilities: '531000000.0000',
            total_equity: '3000000000.0000',
            is_balanced: true,
            lines: [
              {
                code: '100',
                name_vi: 'A. TÀI SẢN NGẮN HẠN',
                opening_amount: '1200000000.0000',
                closing_amount: '2850000000.0000',
              },
              {
                code: '110',
                name_vi: 'I. Tiền và các khoản tương đương tiền',
                opening_amount: '400000000.0000',
                closing_amount: '950000000.0000',
              },
              {
                code: '223',
                name_vi: '- Giá trị hao mòn lũy kế (*)',
                opening_amount: '-20000000.0000',
                closing_amount: '-39000000.0000',
              },
            ],
          },
          isLoading: false,
          isError: false,
          error: null,
          refetch: vi.fn(),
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
    expect(html).toContain('Số cuối năm');
    expect(html).toContain('Số đầu năm');
    expect(html).toContain('Thuyết minh');
    expect(html).toContain('A. TÀI SẢN NGẮN HẠN');
    expect(html).toContain('1.200.000.000');
    expect(html).toContain('(39.000.000)');
    expect(html).toContain('V.01');
    expect(html).toContain('Tham số');
    expect(html).toContain('Nạp lại');
    expect(html).toContain('Xuất khẩu');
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
