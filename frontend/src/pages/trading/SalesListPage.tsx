import { Button, Card, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { tradingApi } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';

const SAMPLE_SALES = [
  { id: '1', date: '2026-12-14', invoiceNo: '0000567', customer: 'Cty TNHH Thương mại An Bình', total: 88_000_000, status: 'POSTED' as const },
];

export function SalesListPage({ onCreateNew }: { onCreateNew: () => void }) {
  const { data: remote, isLoading } = useQuery({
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
        total: Number(r.total),
        status: r.status,
      }))
    : SAMPLE_SALES;

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Danh sách Hóa đơn Bán hàng</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
          Lập Hóa đơn Bán
        </Button>
      }
    >
      <Table
        rowKey="id"
        loading={isLoading}
        dataSource={data}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày HĐ', dataIndex: 'date', width: 110 },
          { title: 'Số HĐ', dataIndex: 'invoiceNo', width: 110 },
          { title: 'Khách hàng', dataIndex: 'customer' },
          { title: 'Tổng thanh toán', dataIndex: 'total', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
          { title: 'Trạng thái', dataIndex: 'status', render: (s) => <StatusBadge status={s} /> },
        ]}
      />
    </Card>
  );
}
