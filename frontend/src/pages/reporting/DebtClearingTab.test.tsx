import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import { DebtClearingTab } from './DebtClearingTab';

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

describe('DebtClearingTab behavioral states', () => {
  it('renders partner selector, FIFO clearing button, and info prompt initially', () => {
    mockedUseQuery.mockReturnValue({
      data: [],
      isLoading: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<DebtClearingTab />);
    expect(html).toContain('Phải trả NCC (331)');
    expect(html).toContain('Phải thu KH (131)');
    expect(html).toContain('Tự động cấn trừ FIFO');
    expect(html).toContain('Xác nhận cấn trừ');
  });

  it('renders error alert when unapplied credits or partner query fails', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      error: new Error('CREDITS_ERR'),
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<DebtClearingTab />);
    expect(html).toContain('CREDITS_ERR');
  });
});
