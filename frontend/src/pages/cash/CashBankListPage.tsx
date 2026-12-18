import { Button, Card, Space, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { StatusBadge } from '../../components/StatusBadge';

export interface CashBankListPageProps {
  onCreateNew: () => void;
}

const SAMPLE_CASH = [
  { id: '1', date: '2026-12-18', voucherNo: 'PT-0012', kind: 'Phiếu thu', partner: 'Cty TNHH An Bình', amount: 25_000_000, status: 'POSTED' as const },
];

export function CashBankListPage({ onCreateNew }: CashBankListPageProps) {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Thu / Chi Tiền mặt & Ngân hàng</Typography.Title>}
      extra={
        <Space>
          <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
            Lập Phiếu Thu / Chi
          </Button>
        </Space>
      }
    >
      <Table
        rowKey="id"
        dataSource={SAMPLE_CASH}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày CT', dataIndex: 'date', width: 110 },
          { title: 'Số CT', dataIndex: 'voucherNo', width: 110 },
          { title: 'Loại', dataIndex: 'kind', width: 120 },
          { title: 'Đối tượng', dataIndex: 'partner' },
          { title: 'Số tiền (VND)', dataIndex: 'amount', align: 'right', render: (v: number) => v.toLocaleString('vi-VN') },
          { title: 'Trạng thái', dataIndex: 'status', render: (s) => <StatusBadge status={s} /> },
        ]}
      />
    </Card>
  );
}
