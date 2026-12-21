import { Alert, Button, Card, Spin, Table, Tabs, Typography } from 'antd';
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

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Báo cáo Tài chính ({periodCode})</Typography.Title>}
      extra={
        <Button disabled title="Tính năng xuất PDF/Excel sẽ được triển khai ở giai đoạn sau">
          Xuất PDF / Excel (Sắp có)
        </Button>
      }
    >
      <Tabs
        items={[
          {
            key: 'bs',
            label: `Báo cáo Tình hình Tài chính (B 01-DN — ${asOf})`,
            children: (
              <>
                {bsQuery.isError && (
                  <Alert
                    type="error"
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={`Không tải được B 01-DN: ${getErrorMessage(bsQuery.error)}`}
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
            label: `KQ Hoạt động Kinh doanh (B 02-DN — ${periodCode})`,
            children: (
              <>
                {isQuery.isError && (
                  <Alert
                    type="error"
                    showIcon
                    style={{ marginBottom: 16 }}
                    message={`Không tải được B 02-DN: ${getErrorMessage(isQuery.error)}`}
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
            key: 'cf',
            label: 'Lưu chuyển Tiền tệ (Sắp có)',
            children: (
              <Alert
                type="info"
                showIcon
                message="Báo cáo Lưu chuyển tiền tệ chưa được hỗ trợ ở phiên bản hiện tại (chưa có endpoint backend)."
              />
            ),
          },
        ]}
      />
    </Card>
  );
}
