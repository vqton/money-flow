import { Alert, Button, Card, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { inventoryApi, type InventoryMovementSummaryDto } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';
import { formatVnd } from '../reporting/format';

export function InventoryListPage({ onCreateNew }: { onCreateNew: () => void }) {
  const { data: remote = [], isLoading, isError, error } = useQuery({
    queryKey: ['inventory', 'movements'],
    queryFn: inventoryApi.listMovements,
    retry: false,
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Danh sách Nhập / Xuất / Chuyển kho</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
          Lập Phiếu Kho
        </Button>
      }
    >
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được danh sách phiếu kho: ${(error as Error).message}`}
        />
      )}
      <Table<InventoryMovementSummaryDto>
        rowKey="id"
        loading={isLoading}
        dataSource={remote}
        locale={{ emptyText: 'Chưa có phát sinh nhập/xuất/chuyển kho.' }}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày', dataIndex: 'movement_date', width: 110 },
          { title: 'Số CT', dataIndex: 'voucher_number', width: 140, render: (v: string | null) => v ?? 'Chuyển kho' },
          { title: 'Loại', dataIndex: 'movement_type', width: 120 },
          { title: 'Kho', dataIndex: 'warehouse_name', width: 140 },
          { title: 'Hàng hóa', key: 'item', render: (_v, r) => `${r.item_sku} — ${r.item_name}` },
          { title: 'SL', dataIndex: 'qty', align: 'right', width: 100 },
          { title: 'Giá trị (đ)', dataIndex: 'total_value', align: 'right', width: 130, render: (v: string) => formatVnd(v) },
          { title: 'Trạng thái', dataIndex: 'status', width: 120, render: (s) => <StatusBadge status={s} /> },
        ]}
      />
    </Card>
  );
}
