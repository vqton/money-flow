import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import { CurrenciesTab } from './CurrenciesTab';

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

describe('CurrenciesTab behavioral states', () => {
  it('renders currency config (VND, USD, EUR, JPY, 515/635/4131) and latest rate', () => {
    mockedUseQuery.mockReturnValue({
      data: [
        {
          id: 1,
          currency_code: 'USD',
          rate_date: '2026-12-30',
          rate: '25450.0000',
        },
      ],
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<CurrenciesTab />);
    expect(html).toContain('USD');
    expect(html).toContain('515');
    expect(html).toContain('635');
    expect(html).toContain('4131');
    expect(html).toContain('25.450');
    expect(html).toContain('Cập nhật tỷ giá');
  });

  it('renders error alert when exchange rates query fails', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('FX_RATE_ERR'),
    } as unknown as ReturnType<typeof useQuery>);
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(<CurrenciesTab />);
    expect(html).toContain('FX_RATE_ERR');
  });
});
