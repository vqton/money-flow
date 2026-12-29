import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useQuery } from '@tanstack/react-query';
import { buildIncomeStatementRows, FinancialStatementsPage } from './FinancialStatementsPage';
import { buildCashFlowRows } from './CashFlowTab';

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
    expect(html).toContain('B03-DNN');
    expect(html).toContain('B09-DNN');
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

  it('builds 16 statutory B 02-DN lines with derived 40/50, prior_period comparison, and hideZeroRows filter', () => {
    const rows = buildIncomeStatementRows(
      {
        regime_code: 'TT99_2025',
        form_code: 'B 02-DN',
        period_code: '2026-12',
        gross_revenue: '2450000000',
        revenue_deductions: '0',
        revenue: '2450000000',
        cogs: '1420000000',
        gross_profit: '1030000000',
        financial_income: '15000000',
        financial_expenses: '5000000',
        selling_expenses: '180000000',
        admin_expenses: '240000000',
        operating_expenses: '420000000',
        operating_profit: '620000000',
        other_income: '20000000',
        other_expenses: '5000000',
        cit_expense: '127000000',
        net_profit: '508000000',
        prior_period: {
          period_code: '2026-11',
          gross_revenue: '1000000000',
          revenue_deductions: '0',
          revenue: '1000000000',
          cogs: '600000000',
          gross_profit: '400000000',
          operating_expenses: '100000000',
          net_profit: '300000000',
        },
      },
      false,
    );
    expect(rows).toHaveLength(16);
    expect(rows.find((r) => r.code === '40')?.current_amount).toBe('15000000.0000');
    expect(rows.find((r) => r.code === '50')?.current_amount).toBe('635000000.0000');
    expect(rows.find((r) => r.code === '01')?.prior_amount).toBe('1000000000');

    const filtered = buildIncomeStatementRows(
      {
        period_code: '2026-12',
        gross_revenue: '1000000',
        revenue_deductions: '0',
        revenue: '1000000',
        cogs: '0',
        gross_profit: '1000000',
        operating_expenses: '0',
        net_profit: '1000000',
      },
      true,
    );
    expect(filtered.some((r) => r.code === '02')).toBe(false);
    expect(filtered.some((r) => r.code === '10')).toBe(true);
    expect(filtered.some((r) => r.code === '60')).toBe(true);

    const tt133Rows = buildIncomeStatementRows(
      {
        regime_code: 'TT133_2016',
        form_code: 'B02-DNN',
        period_code: '2026-12',
        gross_revenue: '50000000',
        revenue_deductions: '0',
        revenue: '50000000',
        cogs: '0',
        gross_profit: '50000000',
        selling_expenses: '0',
        admin_expenses: '37050000',
        operating_expenses: '37050000',
        operating_profit: '12950000',
        net_profit: '12950000',
      },
      false,
    );
    expect(tt133Rows.find((r) => r.code === '24')?.current_amount).toBe('37050000.0000');
    expect(tt133Rows.some((r) => r.code === '25')).toBe(false);
    expect(tt133Rows.some((r) => r.code === '26')).toBe(false);
  });

  it('renders B 02-DN 5-column DOM table and error Alert when pl tab is active', () => {
    mockedUseQuery.mockImplementation((opts) => {
      const key = (opts as { queryKey: string[] }).queryKey;
      if (key[1] === 'income-statement') {
        return {
          data: {
            regime_code: 'TT99_2025',
            form_code: 'B 02-DN',
            period_code: '2026-12',
            gross_revenue: '100000000',
            revenue_deductions: '0',
            revenue: '100000000',
            cogs: '80000000',
            gross_profit: '20000000',
            operating_expenses: '5000000',
            net_profit: '15000000',
            prior_period: {
              period_code: '2026-11',
              revenue: '0',
              cogs: '0',
              gross_profit: '0',
              operating_expenses: '154555000',
              net_profit: '-154555000',
            },
          },
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      return { data: undefined, isLoading: false, isError: false, error: null } as unknown as ReturnType<typeof useQuery>;
    });
    const plHtml = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" defaultTab="pl" />);
    expect(plHtml).toContain('Kỳ này');
    expect(plHtml).toContain('Kỳ trước');
    expect(plHtml).toContain('VI.01');
    expect(plHtml).toContain('(154.555.000)');

    mockedUseQuery.mockImplementation((opts) => {
      const key = (opts as { queryKey: string[] }).queryKey;
      if (key[1] === 'income-statement') {
        return {
          data: undefined,
          isLoading: false,
          isError: true,
          error: new Error('IS_LOAD_ERR'),
        } as unknown as ReturnType<typeof useQuery>;
      }
      return { data: undefined, isLoading: false, isError: false, error: null } as unknown as ReturnType<typeof useQuery>;
    });
    const errHtml = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" defaultTab="pl" />);
    expect(errHtml).toContain('IS_LOAD_ERR');
  });

  it('builds structured B 03-DN rows and renders CashFlowTab & FinancialNotesTab states', () => {
    const cfData = {
      from_date: '2026-12-01',
      to_date: '2026-12-31',
      operating_cash_flow: '65000000',
      investing_cash_flow: '0',
      financing_cash_flow: '0',
      net_cash_flow: '65000000',
      opening_cash: '3000000000',
      closing_cash: '3065000000',
      is_reconciled: true,
      lines: [
        { code: '01', name_vi: 'Tiền thu từ bán hàng, CCDV', amount: '110000000' },
        { code: '02', name_vi: 'Tiền chi trả NCC hàng hóa, DV', amount: '-45000000' },
        { code: '20', name_vi: 'Lưu chuyển tiền thuần từ HĐKD', amount: '65000000' },
        { code: '21', name_vi: 'Tiền chi mua sắm TSCĐ', amount: '0' },
        { code: '30', name_vi: 'Lưu chuyển tiền thuần từ HĐĐT', amount: '0' },
        { code: '40', name_vi: 'Lưu chuyển tiền thuần từ HĐTC', amount: '0' },
        { code: '50', name_vi: 'Lưu chuyển tiền thuần trong kỳ', amount: '65000000' },
        { code: '60', name_vi: 'Tiền và tương đương tiền đầu kỳ', amount: '3000000000' },
        { code: '70', name_vi: 'Tiền và tương đương tiền cuối kỳ', amount: '3065000000' },
      ],
    };

    const fullRows = buildCashFlowRows(cfData, false);
    expect(fullRows.some((r) => r.code === 'SEC-1')).toBe(true);
    expect(fullRows.find((r) => r.code === '70')?.note_ref).toBe('V.01');
    const filteredRows = buildCashFlowRows(cfData, true);
    expect(filteredRows.some((r) => r.code === '21')).toBe(false);
    expect(filteredRows.some((r) => r.code === '30')).toBe(true);

    mockedUseQuery.mockImplementation((opts) => {
      const key = (opts as { queryKey: string[] }).queryKey;
      if (key[0] === 'report-cf') {
        return { data: cfData, isLoading: false, isError: false, error: null } as unknown as ReturnType<typeof useQuery>;
      }
      if (key[1] === 'financial-notes') {
        return {
          data: {
            as_of: '2026-12-31',
            period_code: '2026-12',
            company: {
              company_id: '0109998888',
              legal_name: 'Công ty TNHH Minh Tâm',
              regime_code: 'TT99_2025',
              fiscal_year_start_month: 1,
              functional_currency: 'VND',
            },
            cash_breakdown: [{ account_code: '1111', name_vi: 'Tiền mặt VND', balance: '100000000' }],
            fixed_assets: [],
            inventory_summary: [
              { sku: 'SP-001', name: 'Laptop Dell', qty_on_hand: '10', total_value: '150000000' },
            ],
            taxes: [],
            equity: [],
            pnl_breakdown: {
              period_code: '2026-12',
              revenue: '100000000',
              cogs: '80000000',
              gross_profit: '20000000',
              operating_expenses: '5000000',
              net_profit: '15000000',
            },
          },
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      return { data: undefined, isLoading: false, isError: false, error: null } as unknown as ReturnType<typeof useQuery>;
    });

    const cfHtml = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" defaultTab="cf" />);
    expect(cfHtml).toContain('I. Lưu chuyển tiền từ hoạt động kinh doanh');
    expect(cfHtml).toContain('(45.000.000)');
    expect(cfHtml).toContain('V.01');

    const notesHtml = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" defaultTab="notes" />);
    expect(notesHtml).toContain('Công ty TNHH Minh Tâm');
    expect(notesHtml).toContain('V.04 Hàng tồn kho');
    expect(notesHtml).toContain('SP-001');
    expect(notesHtml).toContain('Laptop Dell');
    expect(notesHtml).toContain('Phần VI');

    mockedUseQuery.mockImplementation((opts) => {
      const key = (opts as { queryKey: string[] }).queryKey;
      if (key[0] === 'report-cf') {
        return {
          data: { ...cfData, is_reconciled: false },
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      if (key[1] === 'financial-notes') {
        return {
          data: undefined,
          isLoading: false,
          isError: true,
          error: new Error('NOTES_ERR'),
        } as unknown as ReturnType<typeof useQuery>;
      }
      return { data: undefined, isLoading: false, isError: false, error: null } as unknown as ReturnType<typeof useQuery>;
    });
    const cfWarnHtml = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" defaultTab="cf" />);
    expect(cfWarnHtml).toContain('Cảnh báo lệch đối chiếu tiền');
    const notesErrHtml = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" defaultTab="notes" />);
    expect(notesErrHtml).toContain('NOTES_ERR');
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
