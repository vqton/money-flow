import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { PeriodClosePage, formatCloseError } from './PeriodClosePage';

const useQueryMock = vi.fn();
const useMutationMock = vi.fn(() => ({
  mutate: vi.fn(),
  isPending: false,
  isError: false,
  error: null,
}));
const useQueryClientMock = vi.fn(() => ({
  invalidateQueries: vi.fn(),
}));

vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => useQueryMock(opts),
  useMutation: () => useMutationMock(),
  useQueryClient: () => useQueryClientMock(),
}));

describe('PeriodClosePage', () => {
  it('renders loading state while fetching pre-closing health check', () => {
    useQueryMock.mockReturnValue({
      isLoading: true,
      isFetching: true,
      isError: false,
      data: undefined,
      refetch: vi.fn(),
    });
    const html = renderToStaticMarkup(
      <PeriodClosePage activePeriod="2026-02" isClosed={false} onLockPeriod={vi.fn()} />,
    );
    expect(html).toContain('Kiểm tra');
    expect(html).toContain('2026-02');
  });

  it('renders READY_TO_CLOSE with warnings and NOT_AVAILABLE checks', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isFetching: false,
      isError: false,
      data: {
        company_id: '0300000112',
        period_code: '2026-02',
        start_date: '2026-02-01',
        end_date: '2026-02-28',
        is_closed: false,
        closed_at: null,
        closed_by: null,
        overall_readiness: 'READY_TO_CLOSE',
        blocking_count: 0,
        warning_count: 1,
        unavailable_count: 1,
        generated_at: '2026-02-28T10:00:00Z',
        checks: [
          {
            code: 'GL_TRIAL_BALANCE',
            name: 'Cân đối Sổ cái & Chứng từ',
            status: 'PASS',
            severity: 'BLOCKING',
            message: 'Tổng Nợ = Tổng Có = 1000000 VND',
            affected_count: 0,
            amount: '0',
            action_path: 'trial-balance',
            source: 'vouchers',
          },
          {
            code: 'DOCUMENTS_COMPLETENESS',
            name: 'Hồ sơ & Chứng từ đính kèm',
            status: 'WARNING',
            severity: 'WARNING',
            message: 'Có 2 chứng từ chưa đính kèm tệp gốc.',
            affected_count: 2,
            amount: null,
            action_path: 'documents',
            source: 'documents',
          },
          {
            code: 'CASH_BANK_RECONCILIATION',
            name: 'Đối chiếu Sao kê Ngân hàng (TK 111/112)',
            status: 'NOT_AVAILABLE',
            severity: 'INFORMATIONAL',
            message: 'Chưa có dữ liệu sao kê ngân hàng.',
            affected_count: 0,
            amount: null,
            action_path: 'cash-bank-list',
            source: 'bank_accounts',
          },
        ],
      },
      refetch: vi.fn(),
    });

    const html = renderToStaticMarkup(
      <PeriodClosePage
        activePeriod="2026-02"
        isClosed={false}
        onLockPeriod={vi.fn()}
        onNavigate={vi.fn()}
      />,
    );
    expect(html).toContain('Sẵn sàng khóa sổ');
    expect(html).toContain('Cảnh báo (1)');
    expect(html).toContain('Chưa hỗ trợ');
    expect(html).toContain('Xem chi tiết');
    expect(html).toContain('Khấu trừ thuế GTGT (3331 → 1331)');
    expect(html).toContain('Kết chuyển lãi lỗ (911 → 4212)');
  });

  it('renders BLOCKED state with disabled close button and blocker explanation', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isFetching: false,
      isError: false,
      data: {
        company_id: '0300000112',
        period_code: '2026-02',
        start_date: '2026-02-01',
        end_date: '2026-02-28',
        is_closed: false,
        closed_at: null,
        closed_by: null,
        overall_readiness: 'BLOCKED',
        blocking_count: 1,
        warning_count: 0,
        unavailable_count: 0,
        generated_at: '2026-02-28T10:00:00Z',
        checks: [
          {
            code: 'INVENTORY_RECONCILIATION',
            name: 'Đối chiếu Kho & Sổ cái 156',
            status: 'BLOCKED',
            severity: 'BLOCKING',
            message: 'Chênh lệch Kho vs TK 156 = 50000',
            affected_count: 1,
            amount: '50000',
            action_path: 'inventory-valuation',
            source: 'inventory_balances',
          },
        ],
      },
      refetch: vi.fn(),
    });

    const html = renderToStaticMarkup(
      <PeriodClosePage activePeriod="2026-02" isClosed={false} onLockPeriod={vi.fn()} />,
    );
    expect(html).toContain('Bị chặn (1 lỗi)');
    expect(html).toContain('Vấn đề chặn khóa sổ (1)');
    expect(html).toContain('50000 VND');
    expect(html).toContain('disabled=""');
  });

  it('renders error alert and closed-period metadata', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isFetching: false,
      isError: true,
      error: new Error('Period not found'),
      data: undefined,
      refetch: vi.fn(),
    });
    const errHtml = renderToStaticMarkup(
      <PeriodClosePage activePeriod="2026-02" isClosed={false} onLockPeriod={vi.fn()} />,
    );
    expect(errHtml).toContain('Không tải được kết quả kiểm tra cuối kỳ');
    expect(errHtml).toContain('Period not found');

    useQueryMock.mockReturnValue({
      isLoading: false,
      isFetching: false,
      isError: false,
      data: {
        company_id: '0300000112',
        period_code: '2026-01',
        start_date: '2026-01-01',
        end_date: '2026-01-31',
        is_closed: true,
        closed_at: '2026-01-31T23:59:00Z',
        closed_by: 1,
        overall_readiness: 'CLOSED',
        blocking_count: 0,
        warning_count: 0,
        unavailable_count: 0,
        generated_at: '2026-02-01T00:00:00Z',
        checks: [],
      },
      refetch: vi.fn(),
    });
    const closedHtml = renderToStaticMarkup(
      <PeriodClosePage activePeriod="2026-01" isClosed={true} onLockPeriod={vi.fn()} />,
    );
    expect(closedHtml).toContain('Kỳ 2026-01 đã được khóa sổ.');
    expect(closedHtml).toContain('2026-01-31T23:59:00Z');
    expect(closedHtml).toContain('Mở lại kỳ kế toán');
    expect(closedHtml).toContain('Quy trình Khóa sổ Cuối kỳ');
    expect(closedHtml).toContain('Khóa sổ Năm tài chính 2026');
  });

  it('maps technical close error codes to clear Vietnamese explanations', () => {
    expect(formatCloseError(new Error('PERIOD_CLOSE_BLOCKED: PERIODIC_COSTING'))).toContain(
      'Không thể khóa sổ vì còn vấn đề bắt buộc chưa đạt',
    );
    expect(formatCloseError(new Error('PERIOD_ALREADY_CLOSED'))).toContain(
      'Kỳ kế toán này đã được khóa sổ trước đó',
    );
  });
});
