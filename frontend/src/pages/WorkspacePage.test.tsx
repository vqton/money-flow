import { describe, expect, it, vi, beforeEach } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { apiFetch, setExpectedClientContext } from '../api/client';

const cancelQueriesMock = vi.fn(async () => undefined);
const clearMock = vi.fn();
const invalidateQueriesMock = vi.fn(async () => undefined);

vi.mock('@tanstack/react-query', () => ({
  useQuery: ({ queryKey }: { queryKey: unknown[] }) => {
    if (queryKey[0] === 'firm' && queryKey[1] === 'clients') {
      return {
        data: [
          { company_id: '0300000001', legal_name: 'Company A', status: 'ACTIVE', database_name: 'db_a' },
          { company_id: '0300000002', legal_name: 'Company B', status: 'ACTIVE', database_name: 'db_b' },
        ],
        isLoading: false,
      };
    }
    if (queryKey[0] === 'accounting' && queryKey[1] === 'company-profile') {
      return {
        data: {
          company_id: String(queryKey[2] ?? '0300000001'),
          legal_name: queryKey[2] === '0300000002' ? 'Company B' : 'Company A',
          regime_code: queryKey[2] === '0300000002' ? 'TT133_2016' : 'TT99_2025',
          fiscal_year_start_month: 1,
          functional_currency: 'VND',
        },
        isLoading: false,
      };
    }
    if (queryKey[0] === 'accounting' && queryKey[1] === 'periods') {
      return {
        data: [{ period_code: '2026-12', start_date: '2026-12-01', end_date: '2026-12-31', is_closed: false }],
        isLoading: false,
      };
    }
    if (queryKey[0] === 'reporting' && queryKey[1] === 'dashboard-kpis') {
      if (queryKey[2] === '0300000099') {
        return { isError: true, error: new Error('KPI unavailable'), isLoading: false };
      }
      return {
        data: {
          as_of: '2026-12-31',
          cash_and_bank: '1250000',
          ar_total: '880000',
          ap_total: '790000',
          inventory_total: '450000',
        },
        isLoading: false,
        isError: false,
      };
    }
    return { data: [], isLoading: false };
  },
  useMutation: () => ({
    mutate: vi.fn(),
    mutateAsync: vi.fn(async () => undefined),
    isPending: false,
  }),
  useQueryClient: () => ({
    cancelQueries: cancelQueriesMock,
    clear: clearMock,
    invalidateQueries: invalidateQueriesMock,
  }),
}));

import { resolveRouteFromPath, WorkspacePage } from './WorkspacePage';

describe('WorkspacePage client context & cache safety', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setExpectedClientContext(null);
  });

  it('renders active client context for Client A and Client B without leaking previous client name', () => {
    const htmlA = renderToStaticMarkup(
      <WorkspacePage
        me={{ user_id: 1, username: 'owner', full_name: 'Firm Owner', active_company_id: '0300000001' }}
        onLogout={vi.fn()}
      />,
    );
    expect(htmlA).toContain('0300000001');
    expect(htmlA).toContain('Company A');
    expect(htmlA).toContain('TT99/2025');

    const htmlB = renderToStaticMarkup(
      <WorkspacePage
        me={{ user_id: 1, username: 'owner', full_name: 'Firm Owner', active_company_id: '0300000002' }}
        onLogout={vi.fn()}
      />,
    );
    expect(htmlB).toContain('0300000002');
    expect(htmlB).toContain('Company B');
    expect(htmlB).toContain('TT133/2016');
    expect(htmlA).toContain('1.250.000');
    expect(htmlA).toContain('880.000');

    const htmlErr = renderToStaticMarkup(
      <WorkspacePage
        me={{ user_id: 1, username: 'owner', full_name: 'Firm Owner', active_company_id: '0300000099' }}
        onLogout={vi.fn()}
      />,
    );
    expect(htmlErr).toContain('KPI unavailable');
  });

  it('resolves URL paths to RouteKey for F5 reload and fallback', () => {
    expect(resolveRouteFromPath('/vouchers', true)).toBe('ACC-GL-001');
    expect(resolveRouteFromPath('/period-close', true)).toBe('ACC-GL-006');
    expect(resolveRouteFromPath('/sales-returns/new', true)).toBe('ACC-SAL-003');
    expect(resolveRouteFromPath('/assets', true)).toBe('ACC-AST-001');
    expect(resolveRouteFromPath('/payroll', true)).toBe('ACC-PAY-001');
    expect(resolveRouteFromPath('/fx-revaluation', true)).toBe('ACC-GL-007');
    expect(resolveRouteFromPath('/unknown', true)).toBe('ACC-DASH-001');
    expect(resolveRouteFromPath('/unknown', false)).toBe('FIRM-DASH-001');
  });

  it('attaches X-Client-Context on client-plane requests and omits it when cleared', async () => {
    const fetchMock = vi.fn<(_url: string, _init?: RequestInit) => Promise<unknown>>(async () => ({
      ok: true,
      status: 200,
      json: async () => [],
    }));
    vi.stubGlobal('fetch', fetchMock);

    setExpectedClientContext('0300000001');
    await apiFetch('/api/v1/accounting/vouchers');
    expect(fetchMock).toHaveBeenCalledWith(
      '/api/v1/accounting/vouchers',
      expect.objectContaining({
        headers: expect.objectContaining({ 'X-Client-Context': '0300000001' }),
      }),
    );

    setExpectedClientContext(null);
    await apiFetch('/api/v1/firm/clients');
    const secondCallInit = fetchMock.mock.calls[1]?.[1];
    expect((secondCallInit?.headers as Record<string, string>)['X-Client-Context']).toBeUndefined();

    vi.unstubAllGlobals();
  });
});
