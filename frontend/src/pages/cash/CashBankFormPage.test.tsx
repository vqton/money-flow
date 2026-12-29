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
});
