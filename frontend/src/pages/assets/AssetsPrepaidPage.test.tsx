import { describe, expect, it, vi } from 'vitest';
import { renderToStaticMarkup } from 'react-dom/server';
import { AssetCardContent } from './AssetCardDrawer';
import { AssetsPrepaidPage } from './AssetsPrepaidPage';
import { AssetRegisterS21Tab } from './AssetRegisterS21Tab';
import { DepreciationScheduleTab } from './DepreciationScheduleTab';

const useQueryMock = vi.fn();
const useMutationMock = vi.fn(() => ({
  mutate: vi.fn(),
  isPending: false,
  isError: false,
  error: null,
  data: undefined,
}));

vi.mock('@tanstack/react-query', () => ({
  useQuery: (opts: unknown) => useQueryMock(opts),
  useMutation: () => useMutationMock(),
  useQueryClient: () => ({ invalidateQueries: vi.fn() }),
}));

describe('AssetsPrepaidPage & FA Hub', () => {
  it('renders loading state and 4 KPI cards', () => {
    useQueryMock.mockReturnValue({ isLoading: true, isError: false, data: undefined });
    const html = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="2026-03" />);
    expect(html).toContain('Tài sản cố định');
    expect(html).toContain('Tổng Nguyên giá');
    expect(html).toContain('Đã khấu hao lũy kế');
    expect(html).toContain('Giá trị còn lại');
    expect(html).toContain('Đang khấu hao');
  });

  it('renders error Alert without sample fallback', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('ASSET_LOAD_FAILED'),
      data: undefined,
    });
    const html = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="2026-03" />);
    expect(html).toContain('ASSET_LOAD_FAILED');
  });

  it('renders empty state and all 5 FA Hub tabs', () => {
    useQueryMock.mockReturnValue({ isLoading: false, isError: false, data: [] });
    const html = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="2026-03" />);
    expect(html).toContain('Chạy khấu hao kỳ 2026-03');
    expect(html).toContain('Bảng tính khấu hao');
    expect(html).toContain('Lịch sử thanh lý');
    expect(html).toContain('Sổ TSCĐ (S21-DN)');
    expect(html).toContain('Chi phí trả trước (242)');
  });

  it('renders fixed asset rows, KPI totals, and Thẻ TS action', () => {
    useQueryMock.mockImplementation((opts: { queryKey: string[] }) => {
      if (opts.queryKey[0] === 'fixed-assets') {
        return {
          isLoading: false,
          isError: false,
          data: [
            {
              id: 1,
              code: 'TSCD-01',
              name: 'Máy chủ Dell',
              asset_account: '211',
              accum_account: '214',
              expense_account: '642',
              original_cost: '36000000',
              accumulated_depreciation: '1000000',
              remaining_nbv: '35000000',
              useful_life_months: 36,
              start_date: '2026-01-01',
              is_active: true,
            },
            {
              id: 2,
              code: 'TSCD-02',
              name: 'Máy in cũ',
              asset_account: '211',
              accum_account: '214',
              expense_account: '642',
              original_cost: '5000000',
              accumulated_depreciation: '5000000',
              remaining_nbv: '0',
              useful_life_months: 24,
              start_date: '2024-01-01',
              is_active: false,
            },
          ],
        };
      }
      if (opts.queryKey[0] === 'assets' && opts.queryKey[1] === 'disposals') {
        return {
          isLoading: false,
          isError: false,
          data: [
            {
              id: 10,
              asset_id: 2,
              disposal_date: '2026-03-15',
              period_code: '2026-03',
              reason: 'Thanh lý hết khấu hao',
              original_cost: '5000000',
              accumulated_depreciation: '5000000',
              net_book_value: '0',
              proceeds_amount: '500000',
              vat_rate: '10',
              vat_amount: '50000',
              voucher_id: 99,
              created_at: '2026-03-15T10:00:00Z',
            },
          ],
        };
      }
      return { isLoading: false, isError: false, data: [] };
    });

    const html = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="2026-03" />);
    expect(html).toContain('TSCD-01');
    expect(html).toContain('Máy chủ Dell');
    expect(html).toContain('41.000.000');
    expect(html).toContain('35.000.000');
    expect(html).toContain('Thẻ TS');
    expect(html).toContain('Thanh lý');
    expect(html).toContain('Đã ghi giảm');
  });

  it('renders DepreciationScheduleTab with per-asset breakdown and total tag', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: false,
      data: [
        {
          id: 1,
          run_id: 5,
          asset_id: 1,
          asset_code: 'TS001',
          asset_name: 'Xe tải Isuzu',
          original_cost: '120000000',
          period_code: '2026-12',
          expense_account: '641',
          opening_accumulated: '40000000',
          depreciation_amount: '5000000',
          closing_accumulated: '45000000',
          remaining_nbv: '75000000',
          voucher_id: 12,
          voucher_number: 'PKT-00012',
        },
      ],
    });

    const html = renderToStaticMarkup(
      <DepreciationScheduleTab
        defaultPeriod="2026-12"
        periods={[
          {
            period_code: '2026-12',
            start_date: '2026-12-01',
            end_date: '2026-12-31',
            is_closed: false,
          },
        ]}
        onRunDepreciation={vi.fn()}
        isRunning={false}
      />,
    );
    expect(html).toContain('TS001');
    expect(html).toContain('Xe tải Isuzu');
    expect(html).toContain('5.000.000');
    expect(html).toContain('PKT-00012');
  });

  it('renders DepreciationScheduleTab error Alert and closed-period warning', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('SCHED_LOAD_FAILED'),
      data: undefined,
    });
    const html = renderToStaticMarkup(
      <DepreciationScheduleTab
        defaultPeriod="2026-12"
        periods={[
          {
            period_code: '2026-12',
            start_date: '2026-12-01',
            end_date: '2026-12-31',
            is_closed: true,
          },
        ]}
        periodsError={new Error('PERIOD_ERR')}
        onRunDepreciation={vi.fn()}
        isRunning={false}
      />,
    );
    expect(html).toContain('SCHED_LOAD_FAILED');
    expect(html).toContain('PERIOD_ERR');
    expect(html).toContain('đã khóa sổ');
    expect(html).toContain('disabled=""');
  });

  it('renders AssetCardDrawer error and disposed history states', () => {
    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: true,
      error: new Error('DETAIL_ERR'),
      data: undefined,
    });
    const errHtml = renderToStaticMarkup(<AssetCardContent assetId={1} />);
    expect(errHtml).toContain('DETAIL_ERR');

    useQueryMock.mockReturnValue({
      isLoading: false,
      isError: false,
      data: {
        asset: {
          id: 1,
          code: 'TS001',
          name: 'Xe tải Isuzu',
          asset_account: '211',
          accum_account: '214',
          expense_account: '641',
          original_cost: '120000000',
          accumulated_depreciation: '45000000',
          remaining_nbv: '75000000',
          useful_life_months: 24,
          start_date: '2026-01-01',
          is_active: false,
        },
        depreciation_history: [
          {
            id: 1,
            run_id: 5,
            asset_id: 1,
            asset_code: 'TS001',
            asset_name: 'Xe tải Isuzu',
            original_cost: '120000000',
            period_code: '2026-12',
            expense_account: '641',
            opening_accumulated: '40000000',
            depreciation_amount: '5000000',
            closing_accumulated: '45000000',
            remaining_nbv: '75000000',
            voucher_id: 12,
            voucher_number: 'PKT-00012',
          },
        ],
        disposal: {
          id: 9,
          asset_id: 1,
          disposal_date: '2026-12-31',
          period_code: '2026-12',
          reason: 'Thanh lý cuối năm',
          original_cost: '120000000',
          accumulated_depreciation: '45000000',
          net_book_value: '75000000',
          proceeds_amount: '0',
          vat_rate: '0',
          vat_amount: '0',
          voucher_id: 22,
          created_at: '2026-12-31T00:00:00Z',
        },
      },
    });
    const okHtml = renderToStaticMarkup(<AssetCardContent assetId={1} />);
    expect(okHtml).toContain('TS001');
    expect(okHtml).toContain('Thanh lý cuối năm');
    expect(okHtml).toContain('PKT-00012');
    expect(okHtml).toContain('Đã ghi giảm');
  });

  it('renders AssetRegisterS21Tab statutory columns and print button', () => {
    const html = renderToStaticMarkup(
      <AssetRegisterS21Tab
        assets={[
          {
            id: 1,
            code: 'TS001',
            name: 'Xe tải Isuzu',
            asset_account: '211',
            accum_account: '214',
            expense_account: '642',
            original_cost: '120000000',
            accumulated_depreciation: '45000000',
            remaining_nbv: '75000000',
            useful_life_months: 24,
            start_date: '2026-01-01',
            is_active: true,
          },
        ]}
        disposals={[]}
      />,
    );
    expect(html).toContain('Sổ Tài sản cố định (Mẫu S21-DN)');
    expect(html).toContain('In Sổ S21-DN');
    expect(html).toContain('TS001');
    expect(html).toContain('75.000.000');
  });

  it('normalizes MM/YYYY period and disables run button when period is empty', () => {
    useQueryMock.mockReturnValue({ isLoading: false, isError: false, data: [] });
    const normalized = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="03/2026" />);
    expect(normalized).toContain('Chạy khấu hao kỳ 2026-03');

    const empty = renderToStaticMarkup(<AssetsPrepaidPage activePeriod="" />);
    expect(empty).toContain('disabled=""');
  });
});
