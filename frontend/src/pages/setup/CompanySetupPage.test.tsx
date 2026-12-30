import { describe, expect, it, vi, beforeEach } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { CompanySetupPage } from './CompanySetupPage';

const useQueryMock = vi.fn();

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useQuery: (...args: unknown[]) => useQueryMock(...args),
  };
});

describe('CompanySetupPage behavioral states', () => {
  beforeEach(() => {
    useQueryMock.mockReset();
  });

  it('renders company profile from /api/v1/accounting/company', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: false,
      data: {
        company_id: '0312345678',
        legal_name: 'Cong ty TNHH Mau Test',
        regime_code: 'TT99_2025',
        fiscal_year_start_month: 1,
        functional_currency: 'VND',
      },
    });
    const html = renderToStaticMarkup(
      <CompanySetupPage companyId="0312345678" legalName="Cong ty TNHH Mau Test" />,
    );
    expect(html).toContain('0312345678');
    expect(html).toContain('Thông tư 99/2025/TT-BTC');
    expect(html).toContain('VND');
    expect(html).toContain('Thông tin &amp; Chế độ');
    expect(html).toContain('Loại tiền &amp; Tỷ giá');
    expect(html).toContain('Biểu thuế GTGT &amp; TNCN');
  });

  it('renders error alert when company profile fails to load', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('403 Forbidden'),
      data: undefined,
    });
    const html = renderToStaticMarkup(
      <CompanySetupPage companyId="0312345678" legalName="Cong ty TNHH Mau Test" />,
    );
    expect(html).toContain('Không tải được thông tin doanh nghiệp');
    expect(html).toContain('403 Forbidden');
  });
});
