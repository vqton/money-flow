import { Alert, Button, Card, Space, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { tradingApi } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';

export function SalesListPage({
  onCreateNew,
  onSalesReturn,
}: {
  onCreateNew: () => void;
  onSalesReturn?: () => void;
}) {
  const { data: remote, isLoading, isError, error } = useQuery({
    queryKey: ['trading', 'sales'],
    queryFn: tradingApi.listSales,
    retry: false,
  });

  const data = remote
    ? remote.map((r) => ({
        id: r.id,
        date: r.date,
        invoiceNo: r.invoice_no,
        customer: r.customer,
        total: r.total,
        status: r.status,
      }))
    : [];

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Danh sách Hóa đơn Bán hàng</Typography.Title>}
      extra={
        <Space>
          {onSalesReturn && (
            <Button onClick={onSalesReturn}>Hàng bán bị trả lại (521)</Button>
          )}
          <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
            Lập Hóa đơn Bán
          </Button>
        </Space>
      }
    >
      {isError && (
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={`Không tải được danh sách bán hàng: ${(error as Error).message}`} />
      )}
      <Table
        rowKey="id"
        loading={isLoading}
        dataSource={data}
        locale={{ emptyText: 'Chưa có chứng từ bán hàng.' }}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày HĐ', dataIndex: 'date', width: 110 },
          { title: 'Số HĐ', dataIndex: 'invoiceNo', width: 150 },
          { title: 'Khách hàng', dataIndex: 'customer' },
          { title: 'Tổng thanh toán (đ)', dataIndex: 'total', align: 'right' },
          { title: 'Trạng thái', dataIndex: 'status', render: (s) => <StatusBadge status={s} /> },
        ]}
      />
    </Card>
  );
}
