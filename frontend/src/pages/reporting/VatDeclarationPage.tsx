import { Alert, Button, Card, Table, Tabs, Typography, message } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { reportingApi } from '../../api/client';

export function VatDeclarationPage({ activePeriod = '12/2026' }: { activePeriod?: string }) {
  const { data, isLoading, isError, error } = useQuery({
    queryKey: ['reporting', 'vat', activePeriod],
    queryFn: () => reportingApi.vatDeclaration(activePeriod),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Bảng kê & Tờ khai Thuế GTGT ({activePeriod})</Typography.Title>}
      extra={<Button type="primary" onClick={() => void message.info('Đang xuất tờ khai 01/GTGT...')}>Xuất Excel / XML</Button>}
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được dữ liệu thuế GTGT: ${(error as Error).message}`}
        />
      )}
      <Tabs
        items={[
          {
            key: 'in',
            label: 'Bảng kê Mua vào',
            children: (
              <Table
                rowKey="id"
                loading={isLoading}
                pagination={false}
                dataSource={(data?.in_list ?? []) as Record<string, unknown>[]}
                locale={{ emptyText: 'Chưa có hóa đơn mua vào trong kỳ.' }}
                columns={[
                  { title: 'Số HĐ', dataIndex: 'invoiceNo', width: 120 },
                  { title: 'Người bán', dataIndex: 'partner' },
                  { title: 'Giá trị HHDV chưa thuế', dataIndex: 'base', align: 'right', render: (v: number) => (v ?? 0).toLocaleString('vi-VN') },
                  { title: 'Thuế GTGT', dataIndex: 'vat', align: 'right', render: (v: number) => (v ?? 0).toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
          {
            key: 'out',
            label: 'Bảng kê Bán ra',
            children: (
              <Table
                rowKey="id"
                loading={isLoading}
                pagination={false}
                dataSource={(data?.out_list ?? []) as Record<string, unknown>[]}
                locale={{ emptyText: 'Chưa có hóa đơn bán ra trong kỳ.' }}
                columns={[
                  { title: 'Số HĐ', dataIndex: 'invoiceNo', width: 120 },
                  { title: 'Người mua', dataIndex: 'partner' },
                  { title: 'Doanh thu chưa thuế', dataIndex: 'base', align: 'right', render: (v: number) => (v ?? 0).toLocaleString('vi-VN') },
                  { title: 'Thuế GTGT', dataIndex: 'vat', align: 'right', render: (v: number) => (v ?? 0).toLocaleString('vi-VN') },
                ]}
              />
            ),
          },
        ]}
      />
    </Card>
  );
}
