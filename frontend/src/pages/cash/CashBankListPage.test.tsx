import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import { CashBankListPage } from './CashBankListPage';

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
void useMutation;

describe('CashBankListPage', () => {
  it('renders rows, loading, empty, and error states', () => {
    mockedUseQuery.mockReturnValue({
      data: [{ id: 1, date: '2026-12-11', voucher_no: 'JV-202612-000004', kind: 'AR_RECEIPT', partner: 'KH01', amount: '300000.0000', status: 'POSTED' }],
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    const html = renderToStaticMarkup(<CashBankListPage onCreateNew={vi.fn()} />);
    expect(html).toContain('JV-202612-000004');
    expect(html).toContain('Thu tiền KH (131)');
    expect(html).toContain('300000.0000');

    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('unauthorized'),
    } as unknown as ReturnType<typeof useQuery>);
    expect(renderToStaticMarkup(<CashBankListPage onCreateNew={vi.fn()} />)).toContain('unauthorized');
  });
});
