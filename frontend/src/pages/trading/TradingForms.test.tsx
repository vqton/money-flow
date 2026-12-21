import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import { PurchaseFormPage, computePurchasePreviewScaled } from './PurchaseFormPage';
import { SalesFormPage, computeSalePreviewScaled } from './SalesFormPage';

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

describe('PurchaseFormPage & SalesFormPage', () => {
  it('computes exact BigInt purchase & sale totals without float drift', () => {
    // 2 * 10000.1 + 5000 = 25000.2 -> +10% VAT = 27500.22
    expect(computePurchasePreviewScaled('2', '10000.1', '5000', '10')).toBe(275_002_200n);
    // 0.1 + 0.2 precision check: qty 3 * 0.1 = 0.3 + 0% VAT
    expect(computeSalePreviewScaled('3', '0.1', '0')).toBe(3_000n);
    expect(computeSalePreviewScaled('0', '100', '10')).toBeNull();
  });

  it('renders PurchaseFormPage closed-period warning and server error', () => {
    mockedUseQuery.mockReturnValue({ data: [], isLoading: false } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: true,
      error: new Error('PERIOD_CLOSED'),
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <PurchaseFormPage
        periods={[{ period_code: '2026-12', start_date: '2026-01-01', end_date: '2099-12-31', is_closed: true }]}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(html).toContain('đã khóa');
    expect(html).toContain('PERIOD_CLOSED');
    expect(html).toContain('Mã chống trùng');
  });

  it('renders SalesFormPage INSUFFICIENT_STOCK error and disabled button while pending', () => {
    mockedUseQuery.mockReturnValue({ data: [], isLoading: false } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: true,
      isError: true,
      error: new Error('INSUFFICIENT_STOCK'),
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<SalesFormPage onCancel={vi.fn()} onSaved={vi.fn()} />);
    expect(html).toContain('INSUFFICIENT_STOCK');
    expect(html).toContain('disabled');
  });
});
