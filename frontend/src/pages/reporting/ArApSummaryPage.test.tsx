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

  it('renders populated AR rows and reconciliation status on success', () => {
    mockedUseQuery.mockReturnValue({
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
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<ArApSummaryPage />);
    expect(html).toContain('KH001');
    expect(html).toContain('Cty An Bình');
    expect(html).toContain('88.000.000');
    expect(html).toContain('Khớp');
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
