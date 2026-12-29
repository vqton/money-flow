import { Alert, Button, Card, Space, Table, Typography } from 'antd';
import { PlusOutlined, RollbackOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { tradingApi } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';

export function PurchaseListPage({
  onCreateNew,
  onPurchaseReturn,
}: {
  onCreateNew: () => void;
  onPurchaseReturn?: () => void;
}) {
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
        total: r.total,
        status: r.status,
      }))
    : [];

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Danh sách Hóa đơn Mua hàng</Typography.Title>}
      styles={{
        header: { flexWrap: 'wrap', gap: 8, paddingTop: 12, paddingBottom: 12 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
      extra={
        <Space wrap>
          {onPurchaseReturn && (
            <Button icon={<RollbackOutlined />} onClick={onPurchaseReturn}>
              Trả lại hàng mua
            </Button>
          )}
          <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
            Lập Hóa đơn Mua
          </Button>
        </Space>
      }
    >
      {isError && (
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={`Không tải được danh sách mua hàng: ${(error as Error).message}`} />
      )}
      <Table
        rowKey="id"
        loading={isLoading}
        dataSource={data}
        locale={{ emptyText: 'Chưa có chứng từ mua hàng.' }}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày HĐ', dataIndex: 'date', width: 110 },
          { title: 'Số HĐ', dataIndex: 'invoiceNo', width: 150 },
          { title: 'Nhà cung cấp', dataIndex: 'supplier' },
          { title: 'Tổng thanh toán (đ)', dataIndex: 'total', align: 'right' },
          { title: 'Trạng thái', dataIndex: 'status', render: (s) => <StatusBadge status={s} /> },
        ]}
      />
    </Card>
  );
}
