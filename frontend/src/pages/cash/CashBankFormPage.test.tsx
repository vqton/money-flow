import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import { CashBankFormPage } from './CashBankFormPage';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useQuery: vi.fn(),
    useMutation: vi.fn(),
    useQueryClient: () => ({ invalidateQueries: vi.fn() }),
  };
});

const mockedUseQuery = vi.mocked(useQuery);
const mockedUseMutation = vi.mocked(useMutation);

describe('CashBankFormPage AR/AP settlements', () => {
  it('renders AR receipt and AP payment options, idempotency key, and server error', () => {
    mockedUseQuery.mockReturnValue({ data: undefined, isLoading: false } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: true,
      error: new Error('amount must be > 0'),
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<CashBankFormPage onCancel={vi.fn()} onSaved={vi.fn()} />);
    expect(html).toContain('Thu tiền khách hàng (131)');
    expect(html).toContain('Chi trả nhà cung cấp (331)');
    expect(html).toContain('Tài khoản ngân hàng công ty');
    expect(html).toContain('amount must be &gt; 0');
    expect(html).toContain('Mã chống trùng');
    expect(html).toContain('Loại tiền');
  });

  it('renders master-data error Alert without sample fallback', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      error: new Error('PARTNERS_FETCH_ERR'),
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<CashBankFormPage onCancel={vi.fn()} onSaved={vi.fn()} />);
    expect(html).toContain('PARTNERS_FETCH_ERR');
  });

  it('blocks closed period submissions', () => {
    mockedUseQuery.mockReturnValue({ data: undefined, isLoading: false } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <CashBankFormPage
        periods={[{ period_code: '2026-12', start_date: '2026-01-01', end_date: '2099-12-31', is_closed: true }]}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(html).toContain('đã khóa');
    expect(html).toContain('disabled');
  });

  it('pre-fills initialDraft and renders Cấn trừ vào hóa đơn chưa thu + FIFO button', () => {
    mockedUseQuery.mockImplementation((opts: { queryKey: readonly unknown[] }) => {
      const key = opts.queryKey.join(':');
      if (key.startsWith('treasury:open-invoices')) {
        return {
          data: [
            {
              voucher_id: 55,
              voucher_number: 'BH0055',
              partner_id: 1,
              posting_date: '2026-12-01',
              original_amount: '100000000',
              allocated_amount: '0',
              open_amount: '100000000',
              currency_code: 'VND',
            },
          ],
          isLoading: false,
        } as unknown as ReturnType<typeof useQuery>;
      }
      if (key === 'treasury:ar-ap-summary') {
        return { data: { ar: [], ap: [] }, isLoading: false } as unknown as ReturnType<typeof useQuery>;
      }
      return { data: [], isLoading: false } as unknown as ReturnType<typeof useQuery>;
    });
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <CashBankFormPage
        initialDraft={{
          mode: 'AR_RECEIPT',
          partnerId: 1,
          invoiceId: 55,
          currencyCode: 'VND',
          amount: '100000000',
        }}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(html).toContain('Cấn trừ vào hóa đơn chưa thu');
    expect(html).toContain('Tự động cấn trừ FIFO');
    expect(html).toContain('Xóa cấn trừ');
    expect(html).toContain('BH0055');
  });

  it('pre-fills AP_PAYMENT initialDraft for unpaid supplier bill', () => {
    mockedUseQuery.mockImplementation((opts: { queryKey: readonly unknown[] }) => {
      const key = opts.queryKey.join(':');
      if (key === 'treasury:ar-ap-summary') {
        return { data: { ar: [], ap: [] }, isLoading: false } as unknown as ReturnType<typeof useQuery>;
      }
      if (key.startsWith('treasury:open-invoices')) {
        return {
          data: [
            {
              voucher_id: 88,
              voucher_number: 'HD0088',
              partner_id: 2,
              posting_date: '2026-12-15',
              original_amount: '200000000',
              allocated_amount: '0',
              open_amount: '200000000',
              currency_code: 'VND',
            },
          ],
          isLoading: false,
        } as unknown as ReturnType<typeof useQuery>;
      }
      return { data: [], isLoading: false } as unknown as ReturnType<typeof useQuery>;
    });
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <CashBankFormPage
        initialDraft={{
          mode: 'AP_PAYMENT',
          partnerId: 2,
          invoiceId: 88,
          currencyCode: 'VND',
          amount: '200000000',
        }}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(html).toContain('HD0088');
    expect(html).toContain('Ghi sổ chi trả (331)');
  });
});
