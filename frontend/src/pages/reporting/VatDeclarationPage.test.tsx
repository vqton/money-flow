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

  it('renders VAT summary amounts formatted from Decimal strings', () => {
    mockedUseQuery.mockReturnValue({
      data: {
        period_code: '2026-12',
        output_vat: '10000000.0000',
        input_vat: '4000000.0000',
        net_vat_payable: '6000000.0000',
      },
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<VatDeclarationPage activePeriod="12/2026" />);
    expect(html).toContain('2026-12');
    expect(html).toContain('10.000.000');
    expect(html).toContain('4.000.000');
    expect(html).toContain('6.000.000');
  });

  it('renders empty state when API returns no data', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<VatDeclarationPage activePeriod="12/2026" />);
    expect(html).toContain('Chưa có dữ liệu thuế GTGT trong kỳ.');
  });

  it('renders error alert when API fails', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('500 Server Error'),
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(<VatDeclarationPage activePeriod="12/2026" />);
    expect(html).toContain('Không tải được dữ liệu thuế GTGT: 500 Server Error');
  });
});
