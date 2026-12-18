import { Button, Card, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { StatusBadge } from '../../components/StatusBadge';

export function InventoryListPage({ onCreateNew }: { onCreateNew: () => void }) {
  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Danh sách Nhập / Xuất / Chuyển kho</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
          Lập Phiếu Kho
        </Button>
      }
    >
      <Table
        rowKey="id"
        dataSource={[
          { id: '1', date: '2026-12-10', docNo: 'PNK-0008', kind: 'Nhập kho', warehouse: 'Kho Tổng TP.HCM', status: 'POSTED' as const },
        ]}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày', dataIndex: 'date', width: 110 },
          { title: 'Số phiếu', dataIndex: 'docNo', width: 120 },
          { title: 'Loại', dataIndex: 'kind', width: 120 },
          { title: 'Kho', dataIndex: 'warehouse' },
          { title: 'Trạng thái', dataIndex: 'status', render: (s) => <StatusBadge status={s} /> },
        ]}
      />
    </Card>
  );
}
