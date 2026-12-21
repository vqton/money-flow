import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useQuery } from '@tanstack/react-query';
import { TradingReconciliationCard } from './TradingReconciliationCard';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useQuery: vi.fn(),
  };
});

const mockedUseQuery = vi.mocked(useQuery);

describe('TradingReconciliationCard', () => {
  it('renders loading and error states', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: true,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    expect(renderToStaticMarkup(<TradingReconciliationCard />)).toContain('ant-spin');

    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('network error'),
    } as unknown as ReturnType<typeof useQuery>);
    expect(renderToStaticMarkup(<TradingReconciliationCard />)).toContain('network error');
  });

  it('renders balanced and mismatched reconciliation states', () => {
    mockedUseQuery.mockReturnValue({
      data: {
        inventory_subledger_value: '740000.0000',
        inventory_gl_balance: '740000.0000',
        difference: '0.0000',
        is_reconciled: true,
      },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    const balancedHtml = renderToStaticMarkup(<TradingReconciliationCard />);
    expect(balancedHtml).toContain('Khớp số liệu');
    expect(balancedHtml).toContain('740000.0000');

    mockedUseQuery.mockReturnValue({
      data: {
        inventory_subledger_value: '740000.0000',
        inventory_gl_balance: '700000.0000',
        difference: '40000.0000',
        is_reconciled: false,
      },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    const mismatchHtml = renderToStaticMarkup(<TradingReconciliationCard />);
    expect(mismatchHtml).toContain('Lệch số liệu');
    expect(mismatchHtml).toContain('40000.0000');
  });
});
