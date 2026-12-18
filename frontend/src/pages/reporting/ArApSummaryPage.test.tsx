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

  it('renders populated AR rows on success', () => {
    mockedUseQuery.mockReturnValue({
      data: { ar: [{ code: 'KH001', name: 'Cty An Bình', closing: 88000000, overdue: 0 }], ap: [] },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<ArApSummaryPage />);
    expect(html).toContain('KH001');
    expect(html).toContain('Cty An Bình');
  });

  it('renders empty state when API returns no AR/AP rows', () => {
    mockedUseQuery.mockReturnValue({
      data: { ar: [], ap: [] },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<ArApSummaryPage />);
    expect(html).toContain('Chưa có công nợ phải thu trong kỳ.');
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
