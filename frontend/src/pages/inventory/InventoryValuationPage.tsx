import { Alert, Button, Card, Table, Typography, message } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { inventoryApi, reportingApi } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';
import { getErrorMessage } from '../reporting/format';

export function InventoryValuationPage() {
  const { data: movements = [], isLoading, isError, error } = useQuery({
    queryKey: ['inventory', 'movements'],
    queryFn: inventoryApi.listMovements,
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Tồn kho & Đối chiếu Kho - Sổ cái</Typography.Title>}
      extra={
        <Button
          onClick={() => {
            void reportingApi
              .downloadExcel('inventory-card')
              .then(() => message.success('Đã xuất Thẻ kho S12-DN (.xlsx)'))
              .catch((err) => message.error(getErrorMessage(err)));
          }}
        >
          Xuất Thẻ kho (.xlsx)
        </Button>
      }
    >
      <Alert
        type="warning"
        showIcon
        style={{ marginBottom: 16 }}
        message="Chính sách tính giá xuất kho (Bình quân gia quyền) chưa được phê duyệt"
        description="Hệ thống chỉ hiển thị danh sách phiếu kho thực tế từ máy chủ; không hiển thị đơn giá hoặc giá trị tồn kho tiền tệ cho đến khi chính sách được phê duyệt."
      />
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được dữ liệu kho: ${(error as Error).message}`}
        />
      )}
      <Table
        rowKey="id"
        loading={isLoading}
        dataSource={movements}
        locale={{ emptyText: 'Chưa có phát sinh nhập/xuất kho trong kỳ.' }}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày', dataIndex: 'date', width: 110 },
          { title: 'Số phiếu', dataIndex: 'doc_no', width: 120 },
          { title: 'Loại', dataIndex: 'kind', width: 120 },
          { title: 'Kho', dataIndex: 'warehouse' },
          { title: 'Trạng thái', dataIndex: 'status', render: (s) => <StatusBadge status={s} /> },
        ]}
      />
    </Card>
  );
}
