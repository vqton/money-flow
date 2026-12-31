import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { useMutation, useQuery } from '@tanstack/react-query';
import { CurrenciesTab, VcbSyncContent, pickVcbRate } from './CurrenciesTab';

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
    expect(html).toContain('Lấy tỷ giá VCB');
  });

  it('picks exact VCB rate by statutory basis (TRANSFER / SELL / AVERAGE)', () => {
    const quote = {
      currency_code: 'USD',
      currency_name: 'US DOLLAR',
      buy_cash: '25170.0000',
      buy_transfer: '25200.0000',
      sell: '25500.0000',
      average_rate: '25350',
    };
    expect(pickVcbRate(quote, 'TRANSFER')).toBe('25200.0000');
    expect(pickVcbRate(quote, 'SELL')).toBe('25500.0000');
    expect(pickVcbRate(quote, 'AVERAGE')).toBe('25350');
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

  it('renders VcbSyncContent warning Alert and quote rows', () => {
    const html = renderToStaticMarkup(
      <VcbSyncContent
        vcbDate="2026-12-30"
        onChangeDate={vi.fn()}
        onFetch={vi.fn()}
        isFetching={false}
        vcbBasis="AVERAGE"
        onChangeBasis={vi.fn()}
        vcbError="VCB_OFFLINE_WARNING"
        rates={[
          {
            currency_code: 'USD',
            currency_name: 'US DOLLAR',
            buy_cash: '25170.0000',
            buy_transfer: '25200.0000',
            sell: '25500.0000',
            average_rate: '25350',
          },
        ]}
        selectedCodes={['USD']}
        onToggleCode={vi.fn()}
      />,
    );
    expect(html).toContain('VCB_OFFLINE_WARNING');
    expect(html).toContain('25.200');
    expect(html).toContain('25.500');
    expect(html).toContain('25.350');
  });
});
