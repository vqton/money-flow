import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useQuery } from '@tanstack/react-query';
import { VatDeclarationPage } from './VatDeclarationPage';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return { ...actual, useQuery: vi.fn(), useMutation: vi.fn(() => ({ mutate: vi.fn(), isPending: false })) };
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
    expect(html).toContain('Xuất XML 03/TNDN');
    expect(html).toContain('Xuất XML 05/QTT-TNCN');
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

  it('renders Bảng kê 01/GTGT and CIT provision tabs', () => {
    mockedUseQuery.mockImplementation((opts) => {
      const key = (opts as { queryKey: string[] }).queryKey;
      if (key[1] === 'vat-ledger') {
        return {
          data: [
            {
              voucher_id: 10,
              voucher_number: 'PKT-0010',
              posting_date: '2026-12-15',
              direction: 'OUTPUT',
              invoice_serial: '1C26TAA',
              invoice_no: '0000123',
              invoice_date: '2026-12-15',
              partner_tax_code: '0101234567',
              description: 'Bán hàng',
              vat_amount: '2500000',
            },
          ],
          isLoading: false,
          isError: false,
          error: null,
        } as unknown as ReturnType<typeof useQuery>;
      }
      return {
        data: undefined,
        isLoading: false,
        isError: false,
        error: null,
      } as unknown as ReturnType<typeof useQuery>;
    });

    const html = renderToStaticMarkup(<VatDeclarationPage activePeriod="12/2026" />);
    expect(html).toContain('Bảng kê 01/GTGT');
    expect(html).toContain('Thuế TNDN tạm tính (8211/3334)');
    expect(html).toContain('Xuất XML HTKK (01/GTGT)');
  });
});
