import { Alert, Button, Card, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { inventoryApi } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';

export function InventoryListPage({ onCreateNew }: { onCreateNew: () => void }) {
  const { data: remote, isLoading, isError, error } = useQuery({
    queryKey: ['inventory', 'movements'],
    queryFn: inventoryApi.listMovements,
    retry: false,
  });

  const data = remote
    ? remote.map((r) => ({
        id: r.id,
        date: r.date,
        docNo: r.doc_no,
        kind: r.kind,
        warehouse: r.warehouse,
        status: r.status,
      }))
    : [];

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
      <Table
        rowKey="id"
        loading={isLoading}
        dataSource={data}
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
