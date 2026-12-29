import { useEffect, useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Descriptions,
  Drawer,
  Dropdown,
  Input,
  Modal,
  Space,
  Spin,
  Switch,
  Table,
  Tabs,
  Tag,
  Typography,
  message,
} from 'antd';
import {
  DownloadOutlined,
  FilterOutlined,
  PrinterOutlined,
  ReloadOutlined,
} from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import {
  reportingApi,
  type BalanceSheetLineDto,
  type IncomeStatementDto,
} from '../../api/client';
import {
  addDecimalStrings,
  formatReportAmount,
  formatVnd,
  getErrorMessage,
  isZeroDecimal,
  periodEndDate,
  subDecimalStrings,
  toPeriodCode,
} from './format';

export interface FinancialStatementsPageProps {
  activePeriod: string;
  defaultTab?: 'bs' | 'pl' | 'notes' | 'cf';
  onOpenGeneralLedger?: () => void;
}

interface BsLineMeta {
  level: 0 | 1 | 2;
  isTotal: boolean;
  noteRef?: string;
  accountHint?: string;
}

const BS_NOTE_MAP: Record<string, string> = {
  '110': 'V.01',
  '120': 'V.02',
  '131': 'V.03',
  '140': 'V.04',
  '220': 'V.08',
  '311': 'V.16',
  '313': 'V.17',
  '410': 'V.25',
};

const BS_ACCOUNT_HINT: Record<string, string> = {
  '110': '111, 112',
  '111': '111, 112',
  '131': '131 (Dư Nợ)',
  '132': '331 (Dư Nợ)',
  '140': '151..158',
  '141': '151..158',
  '222': '211, 213',
  '223': '214',
  '311': '331 (Dư Có)',
  '312': '131 (Dư Có)',
  '313': '333',
  '314': '334',
  '411': '411',
  '421': '421',
};

export interface IncomeStatementLineRow {
  code: string;
  name_vi: string;
  note_ref?: string;
  current_amount: string;
  prior_amount: string;
  is_total: boolean;
  is_indented?: boolean;
  account_hint?: string;
}

interface DrillLineState {
  code: string;
  name_vi: string;
  currentLabel: string;
  currentAmount: string;
  priorLabel: string;
  priorAmount: string;
  accountHint?: string;
}

/** Builds all 16 statutory B 02-DN / B02-DNN lines from IncomeStatementDto + prior_period. */
export function buildIncomeStatementRows(
  data: IncomeStatementDto,
  hideZeroRows: boolean,
): IncomeStatementLineRow[] {
  const p = data.prior_period;
  const curOtherProfit = subDecimalStrings(data.other_income ?? '0', data.other_expenses ?? '0');
  const priorOtherProfit = subDecimalStrings(p?.other_income ?? '0', p?.other_expenses ?? '0');
  const curOpProfit =
    data.operating_profit ??
    subDecimalStrings(
      addDecimalStrings(
        data.gross_profit,
        subDecimalStrings(data.financial_income ?? '0', data.financial_expenses ?? '0'),
      ),
      data.operating_expenses,
    );
  const priorOpProfit =
    p?.operating_profit ??
    subDecimalStrings(
      addDecimalStrings(
        p?.gross_profit ?? '0',
        subDecimalStrings(p?.financial_income ?? '0', p?.financial_expenses ?? '0'),
      ),
      p?.operating_expenses ?? '0',
    );
  const curPbt = addDecimalStrings(curOpProfit, curOtherProfit);
  const priorPbt = addDecimalStrings(priorOpProfit, priorOtherProfit);

  const rows: IncomeStatementLineRow[] = [
    {
      code: '01',
      name_vi: '1. Doanh thu bán hàng và cung cấp dịch vụ',
      note_ref: 'VI.01',
      current_amount: data.gross_revenue ?? data.revenue,
      prior_amount: p?.gross_revenue ?? p?.revenue ?? '0',
      is_total: false,
      account_hint: '511',
    },
    {
      code: '02',
      name_vi: '2. Các khoản giảm trừ doanh thu',
      note_ref: 'VI.02',
      current_amount: data.revenue_deductions ?? '0',
      prior_amount: p?.revenue_deductions ?? '0',
      is_total: false,
      account_hint: '521',
    },
    {
      code: '10',
      name_vi: '3. Doanh thu thuần về bán hàng và CCDV (10 = 01 - 02)',
      current_amount: data.revenue,
      prior_amount: p?.revenue ?? '0',
      is_total: true,
      account_hint: '511 - 521',
    },
    {
      code: '11',
      name_vi: '4. Giá vốn hàng bán',
      note_ref: 'VI.03',
      current_amount: data.cogs,
      prior_amount: p?.cogs ?? '0',
      is_total: false,
      account_hint: '632',
    },
    {
      code: '20',
      name_vi: '5. Lợi nhuận gộp về bán hàng và CCDV (20 = 10 - 11)',
      current_amount: data.gross_profit,
      prior_amount: p?.gross_profit ?? '0',
      is_total: true,
    },
    {
      code: '21',
      name_vi: '6. Doanh thu hoạt động tài chính',
      note_ref: 'VI.04',
      current_amount: data.financial_income ?? '0',
      prior_amount: p?.financial_income ?? '0',
      is_total: false,
      account_hint: '515',
    },
    {
      code: '22',
      name_vi: '7. Chi phí tài chính',
      note_ref: 'VI.05',
      current_amount: data.financial_expenses ?? '0',
      prior_amount: p?.financial_expenses ?? '0',
      is_total: false,
      account_hint: '635',
    },
    {
      code: '25',
      name_vi: '8. Chi phí bán hàng',
      note_ref: 'VI.08',
      current_amount: data.selling_expenses ?? '0',
      prior_amount: p?.selling_expenses ?? '0',
      is_total: false,
      account_hint: '641',
    },
    {
      code: '26',
      name_vi: '9. Chi phí quản lý doanh nghiệp',
      note_ref: 'VI.08',
      current_amount: data.admin_expenses ?? data.operating_expenses,
      prior_amount: p?.admin_expenses ?? p?.operating_expenses ?? '0',
      is_total: false,
      account_hint: '642',
    },
    {
      code: '30',
      name_vi: '10. Lợi nhuận thuần từ HĐKD {30 = 20 + (21 - 22) - (25 + 26)}',
      current_amount: curOpProfit,
      prior_amount: priorOpProfit,
      is_total: true,
    },
    {
      code: '31',
      name_vi: '11. Thu nhập khác',
      note_ref: 'VI.06',
      current_amount: data.other_income ?? '0',
      prior_amount: p?.other_income ?? '0',
      is_total: false,
      account_hint: '711',
    },
    {
      code: '32',
      name_vi: '12. Chi phí khác',
      note_ref: 'VI.07',
      current_amount: data.other_expenses ?? '0',
      prior_amount: p?.other_expenses ?? '0',
      is_total: false,
      account_hint: '811',
    },
    {
      code: '40',
      name_vi: '13. Lợi nhuận khác (40 = 31 - 32)',
      current_amount: curOtherProfit,
      prior_amount: priorOtherProfit,
      is_total: true,
    },
    {
      code: '50',
      name_vi: '14. Tổng lợi nhuận kế toán trước thuế (50 = 30 + 40)',
      current_amount: curPbt,
      prior_amount: priorPbt,
      is_total: true,
    },
    {
      code: '51',
      name_vi: '15. Chi phí thuế TNDN hiện hành',
      note_ref: 'VI.10',
      current_amount: data.cit_expense ?? '0',
      prior_amount: p?.cit_expense ?? '0',
      is_total: false,
      account_hint: '8211',
    },
    {
      code: '60',
      name_vi: '16. Lợi nhuận sau thuế TNDN (60 = 50 - 51)',
      current_amount: data.net_profit,
      prior_amount: p?.net_profit ?? '0',
      is_total: true,
    },
  ];

  if (!hideZeroRows) return rows;
  return rows.filter(
    (r) => r.is_total || !isZeroDecimal(r.current_amount) || !isZeroDecimal(r.prior_amount),
  );
}

function getBsLineMeta(code: string, isTt133 = false): BsLineMeta {
  const sectionTotals = isTt133
    ? ['100', '200', '300', '400', '500', '600']
    : ['100', '200', '270', '300', '400', '440'];
  const isSectionTotal = sectionTotals.includes(code);
  const isGroupTotal = [
    '110',
    '120',
    '130',
    '140',
    '150',
    '210',
    '220',
    '230',
    '240',
    '250',
    '260',
    '310',
    '330',
    '410',
    '430',
  ].includes(code);
  return {
    level: isSectionTotal ? 0 : isGroupTotal ? 1 : 2,
    isTotal: isSectionTotal || isGroupTotal,
    noteRef: BS_NOTE_MAP[code],
    accountHint: BS_ACCOUNT_HINT[code],
  };
}

export function FinancialStatementsPage({
  activePeriod,
  defaultTab = 'bs',
  onOpenGeneralLedger,
}: FinancialStatementsPageProps) {
  const periodCode = toPeriodCode(activePeriod);
  const defaultAsOf = periodEndDate(activePeriod);
  const [activeTab, setActiveTab] = useState<'bs' | 'pl' | 'notes' | 'cf'>(defaultTab);
  const [paramsOpen, setParamsOpen] = useState(false);
  const [customAsOf, setCustomAsOf] = useState<string | null>(null);
  const [draftAsOf, setDraftAsOf] = useState<string>(defaultAsOf);
  const [hideZeroRows, setHideZeroRows] = useState(false);
  const [draftHideZero, setDraftHideZero] = useState(false);
  const [negativeInParens, setNegativeInParens] = useState(true);
  const [draftNegativeParens, setDraftNegativeParens] = useState(true);
  const [drillLine, setDrillLine] = useState<DrillLineState | null>(null);

  useEffect(() => {
    setDrillLine(null);
    setCustomAsOf(null);
  }, [activePeriod]);

  const asOf = customAsOf ?? defaultAsOf;

  const bsQuery = useQuery({
    queryKey: ['reporting', 'balance-sheet', asOf],
    queryFn: () => reportingApi.balanceSheet(asOf),
    enabled: Boolean(asOf),
  });
  const isQuery = useQuery({
    queryKey: ['reporting', 'income-statement', periodCode],
    queryFn: () => reportingApi.incomeStatement(periodCode),
    enabled: Boolean(periodCode),
  });
  const fromDate = `${periodCode}-01`;
  const cfQuery = useQuery({
    queryKey: ['report-cf', fromDate, asOf],
    queryFn: () => reportingApi.cashFlow(fromDate, asOf),
    enabled: Boolean(asOf) && Boolean(periodCode),
  });
  const notesQuery = useQuery({
    queryKey: ['reporting', 'financial-notes', asOf, periodCode],
    queryFn: () => reportingApi.financialNotes(asOf, periodCode),
    enabled: Boolean(asOf) && Boolean(periodCode),
  });

  const regimeCode = bsQuery.data?.regime_code ?? isQuery.data?.regime_code ?? 'TT99_2025';
  const isTt133 = regimeCode === 'TT133_2016';

  const rawBsLines: BalanceSheetLineDto[] = bsQuery.data
    ? bsQuery.data.lines && bsQuery.data.lines.length > 0
      ? bsQuery.data.lines
      : [
          {
            code: isTt133 ? '300' : '270',
            name_vi: 'TỔNG CỘNG TÀI SẢN (1*, 2*)',
            opening_amount: '0',
            closing_amount: bsQuery.data.total_assets,
          },
          {
            code: isTt133 ? '400' : '300',
            name_vi: 'NỢ PHẢI TRẢ (3*)',
            opening_amount: '0',
            closing_amount: bsQuery.data.total_liabilities,
          },
          {
            code: isTt133 ? '500' : '400',
            name_vi: 'VỐN CHỦ SỞ HỮU (4*)',
            opening_amount: '0',
            closing_amount: bsQuery.data.total_equity,
          },
        ]
    : [];

  const bsRows = hideZeroRows
    ? rawBsLines.filter(
        (r) =>
          getBsLineMeta(r.code, isTt133).isTotal ||
          !isZeroDecimal(r.opening_amount) ||
          !isZeroDecimal(r.closing_amount),
      )
    : rawBsLines;

  const isRows = isQuery.data ? buildIncomeStatementRows(isQuery.data, hideZeroRows) : [];

  const bsFormLabel = bsQuery.data?.form_code ?? (isTt133 ? 'B01a-DNN' : 'B 01-DN');
  const isFormLabel = isQuery.data?.form_code ?? (isTt133 ? 'B02-DNN' : 'B 02-DN');
  const regimeBadgeLabel = isTt133 ? 'TT133/2016' : 'TT99/2025';

  const exportMenuItems = [
    {
      key: 'xlsx-b01',
      label: `Xuất ${bsFormLabel} (.xlsx)`,
      onClick: () => {
        void reportingApi
          .downloadExcel('b01-dn', { as_of: asOf })
          .then(() => message.success(`Đã xuất ${bsFormLabel} (.xlsx)`))
          .catch((err) => message.error(getErrorMessage(err)));
      },
    },
    {
      key: 'xlsx-b02',
      label: `Xuất ${isFormLabel} (.xlsx)`,
      onClick: () => {
        void reportingApi
          .downloadExcel('b02-dn', { period_code: periodCode })
          .then(() => message.success(`Đã xuất ${isFormLabel} (.xlsx)`))
          .catch((err) => message.error(getErrorMessage(err)));
      },
    },
    {
      key: 'xlsx-b03',
      label: 'Xuất B 03-DN (.xlsx)',
      onClick: () => {
        void reportingApi
          .downloadExcel('b03-dn', { as_of: asOf })
          .then(() => message.success('Đã xuất B 03-DN (.xlsx)'))
          .catch((err) => message.error(getErrorMessage(err)));
      },
    },
    { type: 'divider' as const },
    {
      key: 'xml-htkk',
      label: 'Xuất XML HTKK BCTC',
      disabled: !bsQuery.data?.is_balanced,
      onClick: () => {
        void reportingApi
          .downloadHtkkBctcXml(asOf, periodCode)
          .then(() => message.success(`Đã xuất XML HTKK BCTC (${asOf})`))
          .catch((err) => message.error(getErrorMessage(err)));
      },
    },
  ];

  return (
    <Card
      title={
        <Space wrap size="small">
          <Typography.Title level={4} style={{ margin: 0 }}>
            Báo cáo Tài chính ({periodCode})
          </Typography.Title>
          <Tag color={isTt133 ? 'purple' : 'blue'}>{regimeBadgeLabel}</Tag>
        </Space>
      }
      styles={{
        header: { flexWrap: 'wrap', gap: 8, paddingTop: 12, paddingBottom: 12 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      extra={
        <Space wrap>
          <Button
            icon={<FilterOutlined />}
            onClick={() => {
              setDraftAsOf(asOf);
              setDraftHideZero(hideZeroRows);
              setDraftNegativeParens(negativeInParens);
              setParamsOpen(true);
            }}
          >
            Tham số
          </Button>
          <Button
            icon={<ReloadOutlined />}
            loading={
              bsQuery.isFetching || isQuery.isFetching || notesQuery.isFetching || cfQuery.isFetching
            }
            onClick={() => {
              void bsQuery.refetch();
              void isQuery.refetch();
              void notesQuery.refetch();
              void cfQuery.refetch();
            }}
          >
            Nạp lại
          </Button>
          <Button
            icon={<PrinterOutlined />}
            onClick={() => {
              if (typeof window !== 'undefined' && typeof window.print === 'function') {
                window.print();
              }
            }}
          >
            In
          </Button>
          <Dropdown menu={{ items: exportMenuItems }} trigger={['click']}>
            <Button icon={<DownloadOutlined />}>Xuất khẩu</Button>
          </Dropdown>
          <Button
            type="primary"
            disabled={!bsQuery.data?.is_balanced}
            onClick={() => {
              void reportingApi
                .downloadHtkkBctcXml(asOf, periodCode)
                .then(() => message.success(`Đã xuất XML HTKK BCTC (${asOf})`))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất XML HTKK BCTC
          </Button>
        </Space>
      }
    >
      <Tabs
        activeKey={activeTab}
        onChange={(k) => setActiveTab(k as 'bs' | 'pl' | 'notes' | 'cf')}
        items={[
          {
            key: 'bs',
            label: `Báo cáo Tình hình Tài chính (${bsFormLabel} — ${asOf})`,
            children: (
              <>
                {bsQuery.isError && (
                  <Alert
                    type="error"
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={`Không tải được ${bsFormLabel}: ${getErrorMessage(bsQuery.error)}`}
                  />
                )}
                {bsQuery.data && (
                  <Alert
                    type={bsQuery.data.is_balanced ? 'success' : 'error'}
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={
                      bsQuery.data.is_balanced
                        ? `Cân đối: Tổng Tài sản = Nợ phải trả + Vốn chủ sở hữu (${formatVnd(bsQuery.data.total_assets)} đ)`
                        : 'Cảnh báo mất cân đối: Tổng Tài sản ≠ Nợ phải trả + Vốn chủ sở hữu'
                    }
                    description={`Mẫu số ${bsFormLabel} (${regimeBadgeLabel}) · Tại ngày ${bsQuery.data.as_of}${
                      bsQuery.data.fiscal_year_start
                        ? ` · Số đầu năm: ${bsQuery.data.fiscal_year_start}`
                        : ''
                    }`}
                  />
                )}
                {bsQuery.isLoading ? (
                  <Spin />
                ) : (
                  <Table<BalanceSheetLineDto>
                    rowKey="code"
                    size="small"
                    pagination={false}
                    dataSource={bsRows}
                    locale={{ emptyText: 'Chưa có số liệu Báo cáo Tình hình Tài chính.' }}
                    columns={[
                      {
                        title: 'Chỉ tiêu',
                        dataIndex: 'name_vi',
                        render: (name: string, r) => {
                          const meta = getBsLineMeta(r.code, isTt133);
                          const paddingLeft = meta.level === 2 ? 24 : meta.level === 1 ? 10 : 0;
                          return (
                            <span style={{ paddingLeft, fontWeight: meta.isTotal ? 600 : 400 }}>
                              {name}
                            </span>
                          );
                        },
                      },
                      {
                        title: 'Mã số',
                        dataIndex: 'code',
                        width: 80,
                        align: 'center' as const,
                        render: (code: string) => {
                          const meta = getBsLineMeta(code, isTt133);
                          return (
                            <span style={{ fontWeight: meta.isTotal ? 600 : 400 }}>{code}</span>
                          );
                        },
                      },
                      {
                        title: 'Thuyết minh',
                        key: 'note',
                        width: 110,
                        align: 'center' as const,
                        render: (_v, r) => {
                          const noteRef = getBsLineMeta(r.code, isTt133).noteRef;
                          return noteRef ? (
                            <Button
                              type="link"
                              size="small"
                              onClick={() => setActiveTab('notes')}
                            >
                              {noteRef}
                            </Button>
                          ) : null;
                        },
                      },
                      {
                        title: 'Số cuối năm',
                        dataIndex: 'closing_amount',
                        width: 170,
                        align: 'right' as const,
                        render: (v: string, r) => {
                          const meta = getBsLineMeta(r.code, isTt133);
                          const text = formatReportAmount(v, negativeInParens);
                          return (
                            <Button
                              type="link"
                              size="small"
                              style={{
                                padding: 0,
                                fontVariantNumeric: 'tabular-nums',
                                fontWeight: meta.isTotal ? 600 : 400,
                              }}
                              onClick={() =>
                                setDrillLine({
                                  code: r.code,
                                  name_vi: r.name_vi,
                                  currentLabel: 'Số cuối năm',
                                  currentAmount: r.closing_amount,
                                  priorLabel: 'Số đầu năm',
                                  priorAmount: r.opening_amount,
                                  accountHint: meta.accountHint,
                                })
                              }
                            >
                              {text}
                            </Button>
                          );
                        },
                      },
                      {
                        title: 'Số đầu năm',
                        dataIndex: 'opening_amount',
                        width: 170,
                        align: 'right' as const,
                        render: (v: string, r) => {
                          const meta = getBsLineMeta(r.code, isTt133);
                          return (
                            <span
                              style={{
                                fontVariantNumeric: 'tabular-nums',
                                fontWeight: meta.isTotal ? 600 : 400,
                              }}
                            >
                              {formatReportAmount(v, negativeInParens)}
                            </span>
                          );
                        },
                      },
                    ]}
                  />
                )}
              </>
            ),
          },
          {
            key: 'pl',
            label: `KQ Hoạt động Kinh doanh (${isFormLabel} — ${periodCode})`,
            children: (
              <>
                {isQuery.isError && (
                  <Alert
                    type="error"
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={`Không tải được ${isFormLabel}: ${getErrorMessage(isQuery.error)}`}
                  />
                )}
                {isQuery.isLoading ? (
                  <Spin />
                ) : (
                  <Table<IncomeStatementLineRow>
                    rowKey="code"
                    size="small"
                    pagination={false}
                    dataSource={isRows}
                    locale={{ emptyText: 'Chưa có số liệu Báo cáo KQ hoạt động kinh doanh.' }}
                    columns={[
                      {
                        title: 'Chỉ tiêu',
                        dataIndex: 'name_vi',
                        render: (name: string, r) => (
                          <span
                            style={{
                              paddingLeft: r.is_indented ? 20 : 0,
                              fontWeight: r.is_total ? 600 : 400,
                            }}
                          >
                            {name}
                          </span>
                        ),
                      },
                      {
                        title: 'Mã số',
                        dataIndex: 'code',
                        width: 80,
                        align: 'center' as const,
                        render: (code: string, r) => (
                          <span style={{ fontWeight: r.is_total ? 600 : 400 }}>{code}</span>
                        ),
                      },
                      {
                        title: 'Thuyết minh',
                        dataIndex: 'note_ref',
                        width: 110,
                        align: 'center' as const,
                        render: (noteRef?: string) =>
                          noteRef ? (
                            <Button
                              type="link"
                              size="small"
                              onClick={() => setActiveTab('notes')}
                            >
                              {noteRef}
                            </Button>
                          ) : null,
                      },
                      {
                        title: 'Kỳ này',
                        dataIndex: 'current_amount',
                        width: 170,
                        align: 'right' as const,
                        render: (v: string, r) => (
                          <Button
                            type="link"
                            size="small"
                            style={{
                              padding: 0,
                              fontVariantNumeric: 'tabular-nums',
                              fontWeight: r.is_total ? 600 : 400,
                            }}
                            onClick={() =>
                              setDrillLine({
                                code: r.code,
                                name_vi: r.name_vi,
                                currentLabel: 'Kỳ này',
                                currentAmount: r.current_amount,
                                priorLabel: 'Kỳ trước',
                                priorAmount: r.prior_amount,
                                accountHint: r.account_hint,
                              })
                            }
                          >
                            {formatReportAmount(v, negativeInParens)}
                          </Button>
                        ),
                      },
                      {
                        title: 'Kỳ trước',
                        dataIndex: 'prior_amount',
                        width: 170,
                        align: 'right' as const,
                        render: (v: string, r) => (
                          <span
                            style={{
                              fontVariantNumeric: 'tabular-nums',
                              fontWeight: r.is_total ? 600 : 400,
                            }}
                          >
                            {formatReportAmount(v, negativeInParens)}
                          </span>
                        ),
                      },
                    ]}
                  />
                )}
              </>
            ),
          },
          {
            key: 'notes',
            label: 'Thuyết minh BCTC (B 09-DN)',
            children: (
              <>
                {notesQuery.isError && (
                  <Alert
                    type="error"
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={`Không tải được B 09-DN: ${getErrorMessage(notesQuery.error)}`}
                  />
                )}
                {notesQuery.isLoading ? (
                  <Spin />
                ) : notesQuery.data ? (
                  <Table
                    rowKey={(r) => `${r.group}-${r.account_code}`}
                    size="small"
                    pagination={false}
                    dataSource={[
                      ...notesQuery.data.cash_breakdown.map((x) => ({
                        group: 'Tiền & Tương đương tiền',
                        ...x,
                      })),
                      ...notesQuery.data.fixed_assets.map((x) => ({
                        group: 'Tài sản cố định',
                        ...x,
                      })),
                      ...notesQuery.data.taxes.map((x) => ({
                        group: 'Thuế & Các khoản nộp NSNN',
                        ...x,
                      })),
                      ...notesQuery.data.equity.map((x) => ({ group: 'Vốn chủ sở hữu', ...x })),
                    ]}
                    columns={[
                      { title: 'Nhóm chỉ tiêu', dataIndex: 'group', width: 220 },
                      { title: 'TK', dataIndex: 'account_code', width: 90 },
                      { title: 'Diễn giải', dataIndex: 'name_vi' },
                      {
                        title: 'Số dư (VND)',
                        dataIndex: 'balance',
                        align: 'right' as const,
                        render: (v: string) => formatReportAmount(v, negativeInParens),
                      },
                    ]}
                  />
                ) : (
                  <Typography.Text type="secondary">Chưa có dữ liệu Thuyết minh BCTC.</Typography.Text>
                )}
              </>
            ),
          },
          {
            key: 'cf',
            label: `Lưu chuyển Tiền tệ (B 03-DN — ${periodCode})`,
            children: (
              <>
                {cfQuery.isError && (
                  <Alert
                    type="error"
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={`Không tải được B 03-DN: ${getErrorMessage(cfQuery.error)}`}
                  />
                )}
                {cfQuery.isLoading ? (
                  <Spin />
                ) : cfQuery.data ? (
                  <>
                    <Space wrap style={{ marginBottom: 16 }}>
                      <Tag color="blue">HĐKD (20): {formatVnd(cfQuery.data.operating_cash_flow)} đ</Tag>
                      <Tag color="cyan">HĐĐT (30): {formatVnd(cfQuery.data.investing_cash_flow)} đ</Tag>
                      <Tag color="purple">HĐTC (40): {formatVnd(cfQuery.data.financing_cash_flow)} đ</Tag>
                      <Tag color={cfQuery.data.is_reconciled ? 'green' : 'red'}>
                        Tiền cuối kỳ (70): {formatVnd(cfQuery.data.closing_cash)} đ
                      </Tag>
                    </Space>
                    <Table
                      rowKey="code"
                      size="small"
                      pagination={false}
                      dataSource={cfQuery.data.lines}
                      columns={[
                        { title: 'Mã', dataIndex: 'code', width: 70 },
                        { title: 'Chỉ tiêu (B 03-DN)', dataIndex: 'name_vi' },
                        {
                          title: 'Số tiền (VND)',
                          dataIndex: 'amount',
                          align: 'right' as const,
                          render: (v: string) => formatReportAmount(v, negativeInParens),
                        },
                      ]}
                    />
                  </>
                ) : (
                  <Typography.Text type="secondary">Chưa có dữ liệu Lưu chuyển tiền tệ.</Typography.Text>
                )}
              </>
            ),
          },
        ]}
      />

      <Modal
        title="Chọn tham số báo cáo"
        open={paramsOpen}
        destroyOnHidden
        onCancel={() => setParamsOpen(false)}
        okText="Xem báo cáo"
        onOk={() => {
          const trimmed = draftAsOf.trim();
          setCustomAsOf(trimmed && trimmed !== defaultAsOf ? trimmed : null);
          setHideZeroRows(draftHideZero);
          setNegativeInParens(draftNegativeParens);
          setParamsOpen(false);
        }}
      >
        <Space direction="vertical" style={{ width: '100%' }} size="middle">
          <div>
            <Typography.Text strong style={{ display: 'block', marginBottom: 4 }}>
              Ngày lập báo cáo (Tại ngày):
            </Typography.Text>
            <Input
              type="date"
              value={draftAsOf}
              onChange={(e) => setDraftAsOf(e.target.value)}
            />
          </div>
          <Space style={{ justifyContent: 'space-between', width: '100%' }}>
            <Typography.Text>Ẩn chỉ tiêu có số dư = 0</Typography.Text>
            <Switch checked={draftHideZero} onChange={setDraftHideZero} />
          </Space>
          <Space style={{ justifyContent: 'space-between', width: '100%' }}>
            <Typography.Text>Hiển thị số âm trong ngoặc đơn (...)</Typography.Text>
            <Switch checked={draftNegativeParens} onChange={setDraftNegativeParens} />
          </Space>
        </Space>
      </Modal>

      <Drawer
        title={drillLine ? `Chi tiết chỉ tiêu ${drillLine.code} — ${drillLine.name_vi}` : ''}
        open={Boolean(drillLine)}
        onClose={() => setDrillLine(null)}
        width={420}
      >
        {drillLine && (
          <Space direction="vertical" style={{ width: '100%' }} size="middle">
            <Descriptions bordered size="small" column={1}>
              <Descriptions.Item label="Mã chỉ tiêu">{drillLine.code}</Descriptions.Item>
              <Descriptions.Item label="Tài khoản cấu thành">
                {drillLine.accountHint ?? 'Theo bảng công thức thông tư'}
              </Descriptions.Item>
              <Descriptions.Item label={drillLine.currentLabel}>
                {formatReportAmount(drillLine.currentAmount, negativeInParens)} đ
              </Descriptions.Item>
              <Descriptions.Item label={drillLine.priorLabel}>
                {formatReportAmount(drillLine.priorAmount, negativeInParens)} đ
              </Descriptions.Item>
            </Descriptions>
            {onOpenGeneralLedger && (
              <Button
                type="primary"
                block
                onClick={() => {
                  setDrillLine(null);
                  onOpenGeneralLedger();
                }}
              >
                Mở Sổ cái &amp; Nhật ký chung
              </Button>
            )}
          </Space>
        )}
      </Drawer>
    </Card>
  );
}
