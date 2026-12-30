import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation } from '@tanstack/react-query';
import { PartnerFormContent } from './PartnerFormDrawer';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return {
    ...actual,
    useMutation: vi.fn(),
    useQueryClient: () => ({ invalidateQueries: vi.fn() }),
  };
});

const mockedUseMutation = vi.mocked(useMutation);

describe('PartnerFormDrawer 3-tab & VietQR UI', () => {
  it('renders 3 tabs, VietQR MST lookup button, and 2-level VN address fields in create mode', () => {
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <PartnerFormContent
        partnerType="CUSTOMER"
        editingPartner={null}
        existingPartners={[]}
        onClose={vi.fn()}
      />,
    );

    expect(html).toContain('1. Thông tin chung');
    expect(html).toContain('2. Công nợ &amp; Ngân hàng');
    expect(html).toContain('3. Liên hệ &amp; HĐĐT');
    expect(html).toContain('Tra cứu MST (VietQR)');
    expect(html).toContain('Tỉnh / Thành phố (Cấp 1)');
    expect(html).toContain('Phường/Xã, Đường, Số nhà (Cấp 2)');
    expect(html).toContain('Lưu khách hàng');
  });

  it('renders edit mode button and server error alert', () => {
    mockedUseMutation.mockReturnValue({
      mutate: vi.fn(),
      isPending: false,
      isError: true,
      error: new Error('DUPLICATE_CODE'),
    } as unknown as ReturnType<typeof useMutation>);

    const html = renderToStaticMarkup(
      <PartnerFormContent
        partnerType="SUPPLIER"
        editingPartner={{
          id: 5,
          code: 'NCC01',
          name: 'Cty Vat Tu',
          tax_code: '0316794479',
          province: 'Thành phố Hồ Chí Minh',
          email: 'kt@vattu.vn',
        }}
        existingPartners={[]}
        onClose={vi.fn()}
      />,
    );

    expect(html).toContain('Cập nhật đối tượng');
    expect(html).toContain('DUPLICATE_CODE');
    expect(html).toContain('NCC01');
  });
});
