import { Alert, Button, Card, Table, Tabs, Typography, message } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { reportingApi } from '../../api/client';

export function ArApSummaryPage() {
  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['reporting', 'ar-ap'],
    queryFn: reportingApi.arApSummary,
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Tổng hợp & Tuổi nợ Phải thu / Phải trả</Typography.Title>}
      extra={<Button onClick={() => void message.info('Đang xuất bảng tổng hợp công nợ Excel...')}>Xuất Excel</Button>}
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được báo cáo công nợ: ${(error as Error).message}`}
        />
      )}
      <Tabs
        items={[
          {
            key: 'ar',
            label: 'Phải thu khách hàng (131)',
            children: (
              <Table
                rowKey="code"
                loading={isLoading}
                pagination={false}
                dataSource={(data?.ar ?? []) as Record<string, unknown>[]}
                locale={{ emptyText: 'Chưa có công nợ phải thu trong kỳ.' }}
                columns={[
                  { title: 'Mã KH', dataIndex: 'code', width: 110 },
                  { title: 'Tên khách hàng', dataIndex: 'name' },
                  { title: 'Dư cuối kỳ', dataIndex: 'closing', align: 'right', render: (v: number) => (v ?? 0).toLocaleString('vi-VN') },
                  { title: 'Quá hạn >30 ngày', dataIndex: 'overdue', align: 'right', render: (v: number) => (v ?? 0).toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
          {
            key: 'ap',
            label: 'Phải trả người bán (331)',
            children: (
              <Table
                rowKey="code"
                loading={isLoading}
                pagination={false}
                dataSource={(data?.ap ?? []) as Record<string, unknown>[]}
                locale={{ emptyText: 'Chưa có công nợ phải trả trong kỳ.' }}
                columns={[
                  { title: 'Mã NCC', dataIndex: 'code', width: 110 },
                  { title: 'Tên nhà cung cấp', dataIndex: 'name' },
                  { title: 'Dư cuối kỳ', dataIndex: 'closing', align: 'right', render: (v: number) => (v ?? 0).toLocaleString('vi-VN') },
                  { title: 'Quá hạn >30 ngày', dataIndex: 'overdue', align: 'right', render: (v: number) => (v ?? 0).toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
        ]}
      />
    </Card>
  );
}
