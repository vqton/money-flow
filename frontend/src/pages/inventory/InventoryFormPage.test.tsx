import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import { InventoryFormPage } from './InventoryFormPage';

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

describe('InventoryFormPage (Warehouse Transfer D-01.8)', () => {
  it('renders zero-GL notice, closed-period lock, and server error', () => {
    mockedUseQuery.mockReturnValue({ data: [], isLoading: false, error: null } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: true,
      error: new Error('INSUFFICIENT_STOCK'),
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <InventoryFormPage
        periods={[{ period_code: '2026-12', start_date: '2026-01-01', end_date: '2099-12-31', is_closed: true }]}
        onCancel={vi.fn()}
        onSaved={vi.fn()}
      />,
    );
    expect(html).toContain('Zero GL impact');
    expect(html).toContain('Nhập kho (RECEIPT)');
    expect(html).toContain('Xuất kho (ISSUE)');
    expect(html).toContain('Chuyển kho (TRANSFER)');
    expect(html).toContain('đã khóa');
    expect(html).toContain('INSUFFICIENT_STOCK');
    expect(html).toContain('disabled');
  });
});
