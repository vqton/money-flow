import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useQuery } from '@tanstack/react-query';
import { VatDeclarationPage } from './VatDeclarationPage';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return { ...actual, useQuery: vi.fn() };
});

const mockedUseQuery = vi.mocked(useQuery);

describe('VatDeclarationPage behavioral states', () => {
  it('renders loading state', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: true,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<VatDeclarationPage activePeriod="12/2026" />);
    expect(html).toContain('ant-spin');
  });

  it('renders empty state when API returns no VAT rows', () => {
    mockedUseQuery.mockReturnValue({
      data: { in_list: [], out_list: [] },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<VatDeclarationPage activePeriod="12/2026" />);
    expect(html).toContain('Chưa có hóa đơn mua vào trong kỳ.');
  });

  it('renders error alert when API fails', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('404 Not Found'),
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<VatDeclarationPage activePeriod="12/2026" />);
    expect(html).toContain('Không tải được dữ liệu thuế GTGT: 404 Not Found');
  });
});
