import { useState } from 'react';
import { Alert, Button, Card, Input, Select, Space, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { glApi } from '../../api/client';
import { StatusBadge, type StatusKind } from '../../components/StatusBadge';

export interface VoucherSummary {
  id: string;
  voucherNo: string;
  date: string;
  description: string;
  amount: number;
  status: Extract<StatusKind, 'DRAFT' | 'POSTED' | 'REVERSED'>;
}

export interface VoucherListPageProps {
  onCreateNew: () => void;
  onViewDetail: (voucher: VoucherSummary) => void;
}

export function VoucherListPage({
  onCreateNew,
  onViewDetail,
}: VoucherListPageProps) {
  const { data: remoteVouchers, isLoading, isError, error } = useQuery({
    queryKey: ['gl', 'vouchers'],
    queryFn: glApi.listVouchers,
    retry: false,
  });
  const [search, setSearch] = useState('');
  const [statusFilter, setStatusFilter] = useState<string>('ALL');

  const source: VoucherSummary[] = remoteVouchers
    ? remoteVouchers.map((v) => ({
        id: v.id,
        voucherNo: v.voucher_no,
        date: v.voucher_date,
        description: v.description,
        amount: Number(v.total_amount),
        status: v.status,
      }))
    : [];

  const filtered = source.filter((v) => {
    const q = search.trim().toLowerCase();
    const matchSearch = !q || v.voucherNo.toLowerCase().includes(q) || v.description.toLowerCase().includes(q);
    const matchStatus = statusFilter === 'ALL' || v.status === statusFilter;
    return matchSearch && matchStatus;
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Danh sách Chứng từ</Typography.Title>}
      extra={
        <Button type="primary" icon={<PlusOutlined />} onClick={onCreateNew}>
          Lập Chứng từ
        </Button>
      }
    >
      <Space style={{ marginBottom: 16 }}>
        <Input.Search
          placeholder="Tìm số chứng từ hoặc diễn giải..."
          allowClear
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ width: 300 }}
        />
        <Select
          value={statusFilter}
          onChange={setStatusFilter}
          style={{ width: 170 }}
          options={[
            { value: 'ALL', label: 'Tất cả trạng thái' },
            { value: 'DRAFT', label: 'Nháp' },
            { value: 'POSTED', label: 'Đã ghi sổ' },
            { value: 'REVERSED', label: 'Đã đảo' },
          ]}
        />
      </Space>
      {isError && (
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={`Không tải được danh sách chứng từ: ${(error as Error).message}`} />
      )}
      <Table
        rowKey="id"
        loading={isLoading}
        dataSource={filtered}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Ngày CT', dataIndex: 'date', key: 'date', width: 110 },
          { title: 'Số CT', dataIndex: 'voucherNo', key: 'voucherNo', width: 120 },
          { title: 'Diễn giải', dataIndex: 'description', key: 'description' },
          {
            title: 'Số tiền (VND)',
            dataIndex: 'amount',
            key: 'amount',
            align: 'right',
            render: (val: number) => val.toLocaleString('vi-VN'),
          },
          {
            title: 'Trạng thái',
            dataIndex: 'status',
            key: 'status',
            render: (s: VoucherSummary['status']) => <StatusBadge status={s} />,
          },
          {
            title: 'Hành động',
            key: 'action',
            render: (_, r) => (
              <Button type="link" onClick={() => onViewDetail(r)}>
                Xem chi tiết
              </Button>
            ),
          },
        ]}
      />
    </Card>
  );
}
