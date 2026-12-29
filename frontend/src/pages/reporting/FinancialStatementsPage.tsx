import { Alert, Button, Card, Space, Spin, Table, Tabs, Tag, Typography, message } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { reportingApi } from '../../api/client';
import { formatVnd, getErrorMessage, periodEndDate, toPeriodCode } from './format';

export function FinancialStatementsPage({ activePeriod }: { activePeriod: string }) {
  const periodCode = toPeriodCode(activePeriod);
  const asOf = periodEndDate(activePeriod);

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

  const bsRows = bsQuery.data
    ? [
        { code: '270', name: 'TỔNG CỘNG TÀI SẢN (1*, 2*)', amount: bsQuery.data.total_assets },
        { code: '300', name: 'NỢ PHẢI TRẢ (3*)', amount: bsQuery.data.total_liabilities },
        { code: '400', name: 'VỐN CHỦ SỞ HỮU (4*)', amount: bsQuery.data.total_equity },
      ]
    : [];

  const isRows = isQuery.data
    ? [
        { code: '10', name: 'Doanh thu thuần (511*)', amount: isQuery.data.revenue },
        { code: '11', name: 'Giá vốn hàng bán (632*)', amount: isQuery.data.cogs },
        { code: '20', name: 'Lợi nhuận gộp', amount: isQuery.data.gross_profit },
        { code: '25', name: 'Chi phí bán hàng & QLDN (641*, 642*)', amount: isQuery.data.operating_expenses },
        { code: '50', name: 'Lợi nhuận hoạt động kinh doanh', amount: isQuery.data.net_profit },
      ]
    : [];

  const valueColumns = [
    { title: 'Mã số', dataIndex: 'code', width: 90 },
    { title: 'Chỉ tiêu', dataIndex: 'name' },
    {
      title: 'Số tiền (VND)',
      dataIndex: 'amount',
      align: 'right' as const,
      width: 200,
      render: (v: string) => formatVnd(v),
    },
  ];

  const regimeCode = bsQuery.data?.regime_code ?? isQuery.data?.regime_code ?? 'TT99_2025';
  const isTt133 = regimeCode === 'TT133_2016';
  const bsFormLabel = bsQuery.data?.form_code ?? (isTt133 ? 'B01a-DNN' : 'B 01-DN');
  const isFormLabel = isQuery.data?.form_code ?? (isTt133 ? 'B02-DNN' : 'B 02-DN');
  const regimeBadgeLabel = isTt133 ? 'TT133/2016' : 'TT99/2025';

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
            onClick={() => {
              void reportingApi
                .downloadExcel('b01-dn', { as_of: asOf })
                .then(() => message.success(`Đã xuất ${bsFormLabel} (.xlsx)`))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất {bsFormLabel} (.xlsx)
          </Button>
          <Button
            onClick={() => {
              void reportingApi
                .downloadExcel('b02-dn', { period_code: periodCode })
                .then(() => message.success(`Đã xuất ${isFormLabel} (.xlsx)`))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất {isFormLabel} (.xlsx)
          </Button>
          <Button
            onClick={() => {
              void reportingApi
                .downloadExcel('b03-dn', { as_of: asOf })
                .then(() => message.success('Đã xuất B 03-DN (.xlsx)'))
                .catch((err) => message.error(getErrorMessage(err)));
            }}
          >
            Xuất B 03-DN (.xlsx)
          </Button>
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
                        ? 'Cân đối: Tổng Tài sản = Nợ phải trả + Vốn chủ sở hữu'
                        : 'Cảnh báo mất cân đối: Tổng Tài sản ≠ Nợ phải trả + Vốn chủ sở hữu'
                    }
                  />
                )}
                {bsQuery.isLoading ? (
                  <Spin />
                ) : (
                  <Table
                    rowKey="code"
                    pagination={false}
                    dataSource={bsRows}
                    locale={{ emptyText: 'Chưa có số liệu Báo cáo Tình hình Tài chính.' }}
                    columns={valueColumns}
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
                  <Table
                    rowKey="code"
                    pagination={false}
                    dataSource={isRows}
                    locale={{ emptyText: 'Chưa có số liệu Báo cáo KQ hoạt động kinh doanh.' }}
                    columns={valueColumns}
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
                      ...notesQuery.data.cash_breakdown.map((x) => ({ group: 'Tiền & Tương đương tiền', ...x })),
                      ...notesQuery.data.fixed_assets.map((x) => ({ group: 'Tài sản cố định', ...x })),
                      ...notesQuery.data.taxes.map((x) => ({ group: 'Thuế & Các khoản nộp NSNN', ...x })),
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
                        render: (v: string) => formatVnd(v),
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
                          render: (v: string) => formatVnd(v),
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
    </Card>
  );
}
