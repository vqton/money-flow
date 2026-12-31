import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import { CashBankListPage } from './CashBankListPage';
import { CashBookTab, CashBookView } from './CashBookTab';
import { CashDirectModalContent } from './CashDirectModal';
import { CashTransferModalContent } from './CashTransferModal';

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

describe('CashBankListPage, CashBookTab & Modals', () => {
  it('renders loading and empty states on CashBankListPage', () => {
    mockedUseMutation.mockReturnValue({ mutate: vi.fn(), isPending: false } as unknown as ReturnType<
      typeof useMutation
    >);
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: true,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    const loadingHtml = renderToStaticMarkup(<CashBankListPage onCreateNew={vi.fn()} />);
    expect(loadingHtml).toContain('Tồn quỹ Tiền mặt (111)');

    mockedUseQuery.mockReturnValue({
      data: { cash_balance: '0', bank_balance: '0', total_receipts: '0', total_payments: '0', rows: [] },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    const emptyHtml = renderToStaticMarkup(<CashBankListPage onCreateNew={vi.fn()} />);
    expect(emptyHtml).toContain('Chưa có phát sinh thu/chi.');
  });

  it('renders 4 KPI cards, overview rows, and action triggers', () => {
    mockedUseMutation.mockReturnValue({ mutate: vi.fn(), isPending: false } as unknown as ReturnType<
      typeof useMutation
    >);
    mockedUseQuery.mockReturnValue({
      data: {
        cash_balance: '300000.0000',
        bank_balance: '200000.0000',
        total_receipts: '500000.0000',
        total_payments: '0',
        rows: [
          {
            voucher_id: 1,
            voucher_number: 'PT-202612-0001',
            posting_date: '2026-12-11',
            description: 'Thu khac tien mat',
            status: 'POSTED',
            receipt: '500000.0000',
            payment: '0',
            is_transfer: false,
          },
        ],
      },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<CashBankListPage onCreateNew={vi.fn()} activePeriod="2026-12" />);
    expect(html).toContain('300.000');
    expect(html).toContain('200.000');
    expect(html).toContain('500.000');
    expect(html).toContain('PT-202612-0001');
    expect(html).toContain('Thu / Chi trực tiếp');
    expect(html).toContain('Chuyển tiền nội bộ');
  });

  it('renders error alert when overview fails', () => {
    mockedUseMutation.mockReturnValue({ mutate: vi.fn(), isPending: false } as unknown as ReturnType<
      typeof useMutation
    >);
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('OVERVIEW_ERR'),
    } as unknown as ReturnType<typeof useQuery>);
    expect(renderToStaticMarkup(<CashBankListPage onCreateNew={vi.fn()} />)).toContain('OVERVIEW_ERR');
  });

  it('renders CashBookTab error Alert and CashBookView running balance', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('BOOK_ERR'),
    } as unknown as ReturnType<typeof useQuery>);
    expect(renderToStaticMarkup(<CashBookTab defaultPeriod="2026-12" />)).toContain('BOOK_ERR');

    const html = renderToStaticMarkup(
      <CashBookView
        book={{
          account: '1111',
          period_code: '2026-12',
          opening: '100000',
          closing: '400000',
          rows: [
            {
              voucher_id: 1,
              voucher_number: 'PT-01',
              posting_date: '2026-12-01',
              description: 'Thu',
              receipt: '500000',
              payment: '0',
              balance: '600000',
            },
            {
              voucher_id: 2,
              voucher_number: 'PC-01',
              posting_date: '2026-12-02',
              description: 'Chi',
              receipt: '0',
              payment: '200000',
              balance: '400000',
            },
          ],
        }}
      />,
    );
    expect(html).toContain('100.000');
    expect(html).toContain('600.000');
    expect(html).toContain('400.000');
    expect(html).toContain('PT-01');
  });

  it('renders CashDirectModalContent and CashTransferModalContent fields and account error alerts', () => {
    mockedUseMutation.mockReturnValue({ mutate: vi.fn(), isPending: false } as unknown as ReturnType<
      typeof useMutation
    >);
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('COA_ERR'),
    } as unknown as ReturnType<typeof useQuery>);

    const directHtml = renderToStaticMarkup(<CashDirectModalContent onSuccess={vi.fn()} />);
    expect(directHtml).toContain('COA_ERR');
    expect(directHtml).toContain('TK Tiền (111*/112*)');
    expect(directHtml).toContain('Số hóa đơn');

    const transferHtml = renderToStaticMarkup(<CashTransferModalContent onSuccess={vi.fn()} />);
    expect(transferHtml).toContain('COA_ERR');
    expect(transferHtml).toContain('Chuyển từ TK (Có)');
    expect(transferHtml).toContain('Chuyển đến TK (Nợ)');
  });
});
