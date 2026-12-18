import { Button, Card, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { StatusBadge } from '../../components/StatusBadge';

export function PurchaseListPage({ onCreateNew }: { onCreateNew: () => void }) {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Danh sách Hóa đơn Mua hàng</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
          Lập Hóa đơn Mua
        </Button>
      }
    >
      <Table
        rowKey="id"
        dataSource={[
          { id: '1', date: '2026-12-10', invoiceNo: '0001234', supplier: 'Cty CP Phân phối Nam Việt', total: 110_000_000, status: 'POSTED' as const },
        ]}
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
