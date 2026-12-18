import { Alert, Button, Card, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { tradingApi } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';

export function PurchaseListPage({ onCreateNew }: { onCreateNew: () => void }) {
  const { data: remote, isLoading, isError, error } = useQuery({
    queryKey: ['trading', 'purchases'],
    queryFn: tradingApi.listPurchases,
    retry: false,
  });

  const data = remote
    ? remote.map((r) => ({
        id: r.id,
        date: r.date,
        invoiceNo: r.invoice_no,
        supplier: r.supplier,
        total: Number(r.total),
        status: r.status,
      }))
    : [];

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Danh sách Hóa đơn Mua hàng</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
          Lập Hóa đơn Mua
        </Button>
      }
    >
      {isError && (
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={`Không tải được danh sách mua hàng: ${(error as Error).message}`} />
      )}
      <Table
        rowKey="id"
        loading={isLoading}
        dataSource={data}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày HĐ', dataIndex: 'date', width: 110 },
          { title: 'Số HĐ', dataIndex: 'invoiceNo', width: 110 },
          { title: 'Nhà cung cấp', dataIndex: 'supplier' },
          { title: 'Tổng thanh toán', dataIndex: 'total', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
          { title: 'Trạng thái', dataIndex: 'status', render: (s) => <StatusBadge status={s} /> },
        ]}
      />
    </Card>
  );
}
