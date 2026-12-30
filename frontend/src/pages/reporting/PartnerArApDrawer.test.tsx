import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useQuery } from '@tanstack/react-query';
import { PartnerArApDrawerContent } from './PartnerArApDrawer';
import type { PartnerArApRow } from './arHelpers';

vi.mock('@tanstack/react-query', async () => {
  const actual = await vi.importActual<typeof import('@tanstack/react-query')>('@tanstack/react-query');
  return { ...actual, useQuery: vi.fn() };
});

const mockedUseQuery = vi.mocked(useQuery);

const sampleCustomer: PartnerArApRow = {
  _rowKey: 'kh-1',
  partnerId: 1,
  code: 'KH001',
  name: 'Cty TNHH Minh Anh',
  taxCode: '0101234567',
  bucket0To30: '300000000',
  overdueOver30: '150000000',
  unappliedCredits: '0',
  netBalance: '450000000',
};

const sampleSupplier: PartnerArApRow = {
  _rowKey: 'ncc-2',
  partnerId: 2,
  code: 'NCC01',
  name: 'Cty CP Vật tư Bắc',
  taxCode: '0309998881',
  bucket0To30: '200000000',
  overdueOver30: '0',
  unappliedCredits: '100000000',
  netBalance: '100000000',
};

describe('PartnerArApDrawer behavioral states', () => {
  it('renders customer aging buckets and open invoices on success', () => {
    mockedUseQuery.mockReturnValue({
      data: [
        {
          voucher_id: 101,
          voucher_number: 'BH000124',
          partner_id: 1,
          posting_date: '2026-11-15',
          original_amount: '150000000',
          allocated_amount: '0',
          open_amount: '150000000',
          currency_code: 'VND',
        },
      ],
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(
      <PartnerArApDrawerContent
        open
        partnerType="CUSTOMER"
        partner={sampleCustomer}
        agingRow={{
          partner_id: 1,
          bucket_0_30: '300000000',
          bucket_31_60: '150000000',
          bucket_61_90: '0',
          bucket_over_90: '0',
          unapplied_credits: '0',
          net_balance: '450000000',
        }}
        asOf="2026-12-30"
        onClose={vi.fn()}
        onSettlePayment={vi.fn()}
      />,
    );

    expect(html).toContain('KH001');
    expect(html).toContain('BH000124');
    expect(html).toContain('Thu tiền KH này');
  });

  it('renders supplier aging buckets, unapplied advance tag, and Trả tiền NCC này', () => {
    mockedUseQuery.mockReturnValue({
      data: [
        {
          voucher_id: 202,
          voucher_number: 'HD000451',
          partner_id: 2,
          posting_date: '2026-12-15',
          original_amount: '200000000',
          allocated_amount: '0',
          open_amount: '200000000',
          currency_code: 'VND',
        },
      ],
      isLoading: false,
      isError: false,
      error: null,
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(
      <PartnerArApDrawerContent
        open
        partnerType="SUPPLIER"
        partner={sampleSupplier}
        agingRow={null}
        asOf="2026-12-30"
        onClose={vi.fn()}
        onSettlePayment={vi.fn()}
      />,
    );

    expect(html).toContain('NCC01');
    expect(html).toContain('Trả trước NCC chưa cấn trừ');
    expect(html).toContain('HD000451');
    expect(html).toContain('Trả tiền NCC này');
  });

  it('renders error alert when open-invoices query fails', () => {
    mockedUseQuery.mockReturnValue({
      data: undefined,
      isLoading: false,
      isError: true,
      error: new Error('OPEN_INV_ERR'),
    } as unknown as ReturnType<typeof useQuery>);

    const html = renderToStaticMarkup(
      <PartnerArApDrawerContent
        open
        partnerType="SUPPLIER"
        partner={sampleSupplier}
        agingRow={null}
        asOf="2026-12-30"
        onClose={vi.fn()}
      />,
    );

    expect(html).toContain('OPEN_INV_ERR');
  });
});
