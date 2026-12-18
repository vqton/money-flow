import { Alert, Button, Card, Table, Tabs, Typography, message } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { reportingApi } from '../../api/client';

export function FinancialStatementsPage({ activePeriod = '12/2026' }: { activePeriod?: string }) {
  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['reporting', 'financial-statements', activePeriod],
    queryFn: () => reportingApi.financialStatements(activePeriod),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Báo cáo Tài chính ({activePeriod})</Typography.Title>}
      extra={<Button type="primary" onClick={() => void message.info('Đang xuất bộ Báo cáo Tài chính...')}>Xuất PDF / Excel</Button>}
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được Báo cáo Tài chính: ${(error as Error).message}`}
        />
      )}
      <Tabs
        items={[
          {
            key: 'bs',
            label: 'Báo cáo Tình hình Tài chính',
            children: (
              <Table
                rowKey="code"
                loading={isLoading}
                pagination={false}
                dataSource={(data?.balance_sheet ?? []) as Record<string, unknown>[]}
                locale={{ emptyText: 'Chưa có số liệu Báo cáo Tình hình Tài chính.' }}
                columns={[
                  { title: 'Mã số', dataIndex: 'code', width: 90 },
                  { title: 'Chỉ tiêu', dataIndex: 'name' },
                  { title: 'Số cuối kỳ (VND)', dataIndex: 'amount', align: 'right', render: (v: number) => (v ?? 0).toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
          { key: 'pl', label: 'KQ Hoạt động Kinh doanh', children: <Typography.Text>Chưa có số liệu kết chuyển.</Typography.Text> },
          { key: 'cf', label: 'Lưu chuyển Tiền tệ', children: <Typography.Text>Chưa có số liệu lưu chuyển tiền tệ.</Typography.Text> },
        ]}
      />
    </Card>
  );
}
