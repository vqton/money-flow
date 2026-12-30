import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useQuery } from '@tanstack/react-query';
import { ArApSummaryPage } from './ArApSummaryPage';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return { ...actual, useQuery: vi.fn() };
});

const mockedUseQuery = vi.mocked(useQuery);

describe('ArApSummaryPage behavioral states', () => {
  it('renders loading state', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: true,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<ArApSummaryPage />);
    expect(html).toContain('ant-spin');
  });

  it('renders KPI strip, populated AR rows, open-invoices tab, and reconciliation status on success', () => {
    mockedUseQuery.mockImplementation((opts: { queryKey: readonly unknown[] }) => {
      const key = opts.queryKey.join(':');
      if (key === 'reporting:ar-ap:summary') {
        return {
          data: {
            ar: [{ id: 1, code: 'KH001', name: 'Cty An Bình', tax_code: '0311112222', balance: '88000000.0000' }],
            ap: [],
            ar_subledger_total: '88000000.0000',
            ar_gl_balance: '88000000.0000',
            ar_reconciled: true,
            ap_subledger_total: '0.0000',
            ap_gl_balance: '0.0000',
            ap_reconciled: true,
          },
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      if (key.startsWith('treasury:ar-ap:aging:CUSTOMER')) {
        return {
          data: {
            partner_type: 'CUSTOMER',
            as_of: '2026-12-30',
            total_net_balance: '88000000.0000',
            partners: [
              {
                partner_id: 1,
                bucket_0_30: '50000000.0000',
                bucket_31_60: '38000000.0000',
                bucket_61_90: '0',
                bucket_over_90: '0',
                unapplied_credits: '0',
                net_balance: '88000000.0000',
              },
            ],
          },
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      if (key === 'treasury:open-invoices:CUSTOMER') {
        return {
          data: [
            {
              voucher_id: 10,
              voucher_number: 'BH0001',
              partner_id: 1,
              posting_date: '2026-11-15',
              original_amount: '88000000',
              allocated_amount: '0',
              open_amount: '88000000',
              currency_code: 'VND',
            },
          ],
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      return { data: undefined, isLoading: false, isError: false, error: null } as unknown as ReturnType<
        typeof useQuery
      >;
    });

    const html = renderToStaticMarkup(<ArApSummaryPage onCollectPayment={vi.fn()} />);
    expect(html).toContain('Tổng phải thu (131)');
    expect(html).toContain('Tiền ứng trước (chưa cấn trừ)');
    expect(html).toContain('Hóa đơn chưa thu (1)');
    expect(html).toContain('Hóa đơn mua chưa trả');
    expect(html).toContain('Cấn trừ công nợ (131 / 331)');
    expect(html).toContain('KH001');
    expect(html).toContain('Cty An Bình');
    expect(html).toContain('88.000.000');
    expect(html).toContain('Khớp');
    expect(html).toContain('Thu tiền');
  });

  it('renders warning when AR subledger diverges from GL', () => {
    mockedUseQuery.mockReturnValue({
      data: {
        ar: [],
        ap: [],
        ar_subledger_total: '88000000.0000',
        ar_gl_balance: '87000000.0000',
        ar_reconciled: false,
        ap_subledger_total: '0.0000',
        ap_gl_balance: '0.0000',
        ap_reconciled: true,
      },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<ArApSummaryPage />);
    expect(html).toContain('Lệch');
  });

  it('renders empty state when API returns no AR/AP rows', () => {
    mockedUseQuery.mockReturnValue({
      data: {
        ar: [],
        ap: [],
        ar_subledger_total: '0.0000',
        ar_gl_balance: '0.0000',
        ar_reconciled: true,
        ap_subledger_total: '0.0000',
        ap_gl_balance: '0.0000',
        ap_reconciled: true,
      },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<ArApSummaryPage />);
    expect(html).toContain('Chưa có công nợ phải thu.');
    expect(html).toContain('Tuổi nợ (Aging)');
  });

  it('renders error alert when API fails', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('500 Server Error'),
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<ArApSummaryPage />);
    expect(html).toContain('Không tải được báo cáo công nợ: 500 Server Error');
  });
});
