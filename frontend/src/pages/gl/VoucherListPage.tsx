import { useState } from 'react';
import { Alert, Button, Card, Input, Select, Space, Table, Typography } from 'antd';
import { PlusOutlined } from '@ant-design/icons';
import { useQuery } from '@tanstack/react-query';
import { glApi } from '../../api/client';
import { StatusBadge, type StatusKind } from '../../components/StatusBadge';

export interface VoucherSummary {
  id: number;
  voucherNumber: string;
  postingDate: string;
  periodCode: string;
  description: string;
  status: Extract<StatusKind, 'POSTED' | 'VOIDED'>;
}

export interface VoucherListPageProps {
  onCreateNew: () => void;
  onViewDetail: (voucher: VoucherSummary) => void;
}

export function VoucherListPage({
  onCreateNew,
  onViewDetail,
}: VoucherListPageProps) {
  const [page, setPage] = useState(1);
  const pageSize = 50;
  const { data: voucherPage, isLoading, isError, error } = useQuery({
    queryKey: ['gl', 'vouchers', page, pageSize],
    queryFn: () => glApi.listVouchersPage(pageSize, (page - 1) * pageSize),
    retry: false,
  });
  const [search, setSearch] = useState('');
  const [statusFilter, setStatusFilter] = useState<string>('ALL');

  const source: VoucherSummary[] = voucherPage?.items
    ? voucherPage.items.map((v) => ({
        id: v.id,
        voucherNumber: v.voucher_number,
        postingDate: v.posting_date,
        periodCode: v.period_code,
        description: v.description,
        status: v.status,
      }))
    : [];

  const filtered = source.filter((v) => {
    const q = search.trim().toLowerCase();
    const matchSearch = !q || v.voucherNumber.toLowerCase().includes(q) || v.description.toLowerCase().includes(q);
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
            { value: 'POSTED', label: 'Đã ghi sổ' },
            { value: 'REVERSED', label: 'Đã đảo' },
            { value: 'VOIDED', label: 'Đã hủy (Void)' },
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
        pagination={{
          current: page,
          pageSize,
          total:
            search.trim() || statusFilter !== 'ALL'
              ? filtered.length
              : (voucherPage?.total ?? filtered.length),
          onChange: (nextPage) => setPage(nextPage),
          showSizeChanger: false,
        }}
        columns={[
          { title: 'Ngày HT', dataIndex: 'postingDate', key: 'postingDate', width: 110 },
          { title: 'Kỳ', dataIndex: 'periodCode', key: 'periodCode', width: 90 },
          { title: 'Số CT', dataIndex: 'voucherNumber', key: 'voucherNumber', width: 160 },
          { title: 'Diễn giải', dataIndex: 'description', key: 'description' },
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
