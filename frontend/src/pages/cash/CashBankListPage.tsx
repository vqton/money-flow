import { Alert, Button, Card, Space, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { cashApi } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';

export function CashBankListPage({ onCreateNew }: { onCreateNew: () => void }) {
  const { data: remote, isLoading, isError, error } = useQuery({
    queryKey: ['cash', 'list'],
    queryFn: cashApi.list,
    retry: false,
  });

  const data = remote
    ? remote.map((r) => ({
        id: r.id,
        date: r.date,
        voucherNo: r.voucher_no,
        kind: r.kind === 'AR_RECEIPT' ? 'Thu tiền KH (131)' : r.kind === 'AP_PAYMENT' ? 'Chi trả NCC (331)' : r.kind,
        partner: r.partner,
        amount: r.amount,
        status: r.status,
      }))
    : [];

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
      {isError && (
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={`Không tải được danh sách thu/chi: ${(error as Error).message}`} />
      )}
      <Table
        rowKey="id"
        loading={isLoading}
        dataSource={data}
        locale={{ emptyText: 'Chưa có phát sinh thu/chi.' }}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày CT', dataIndex: 'date', width: 110 },
          { title: 'Số CT', dataIndex: 'voucherNo', width: 150 },
          { title: 'Loại', dataIndex: 'kind', width: 160 },
          { title: 'Đối tượng', dataIndex: 'partner' },
          { title: 'Số tiền (đ)', dataIndex: 'amount', align: 'right' },
          { title: 'Trạng thái', dataIndex: 'status', render: (s) => <StatusBadge status={s} /> },
        ]}
      />
    </Card>
  );
}
