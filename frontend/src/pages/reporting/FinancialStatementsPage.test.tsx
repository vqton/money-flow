import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useQuery } from '@tanstack/react-query';
import { FinancialStatementsPage } from './FinancialStatementsPage';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return { ...actual, useQuery: vi.fn() };
});

const mockedUseQuery = vi.mocked(useQuery);

describe('FinancialStatementsPage behavioral states', () => {
  it('renders loading state', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: true,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" />);
    expect(html).toContain('ant-spin');
  });

  it('renders empty state when API returns no balance sheet rows', () => {
    mockedUseQuery.mockReturnValue({
      data: { balance_sheet: [] },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" />);
    expect(html).toContain('Chưa có số liệu Báo cáo Tình hình Tài chính.');
  });

  it('renders error alert when API fails', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('500 Server Error'),
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<FinancialStatementsPage activePeriod="12/2026" />);
    expect(html).toContain('Không tải được Báo cáo Tài chính: 500 Server Error');
  });
});
