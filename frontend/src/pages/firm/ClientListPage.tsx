import { useState } from 'react';
import { Button, Card, Input, Select, Space, Table, Typography } from 'antd';
import { UserAddOutlined } from '@ant-design/icons';
import type { ClientCompany } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';

export interface ClientListPageProps {
  clients: ClientCompany[];
  loading?: boolean;
  onCreateNew: () => void;
  onSelectDetail: (companyId: string) => void;
  onOpenWorkspace: (companyId: string) => void;
}

export function ClientListPage({
  clients,
  loading,
  onCreateNew,
  onSelectDetail,
  onOpenWorkspace,
}: ClientListPageProps) {
  const [search, setSearch] = useState('');
  const [statusFilter, setStatusFilter] = useState<string>('ALL');

  const filtered = clients.filter((c) => {
    const matchesSearch =
      c.company_id.toLowerCase().includes(search.toLowerCase()) ||
      c.legal_name.toLowerCase().includes(search.toLowerCase());
    const matchesStatus = statusFilter === 'ALL' || c.status === statusFilter;
    return matchesSearch && matchesStatus;
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Danh sách Khách hàng</Typography.Title>}
      extra={
        <Button type="primary" icon={<UserAddOutlined />} onClick={onCreateNew}>
          Tiếp nhận Khách hàng mới
        </Button>
      }
    >
      <Space style={{ marginBottom: 16 }}>
        <Input.Search
          placeholder="Tìm theo MST hoặc tên doanh nghiệp..."
          allowClear
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ width: 320 }}
        />
        <Select
          value={statusFilter}
          onChange={setStatusFilter}
          style={{ width: 180 }}
          options={[
            { value: 'ALL', label: 'Tất cả trạng thái' },
            { value: 'ACTIVE', label: 'Đang hoạt động' },
            { value: 'ONBOARDING', label: 'Chờ hoàn tất' },
            { value: 'SUSPENDED', label: 'Tạm ngưng' },
          ]}
        />
      </Space>

      <Table
        rowKey="company_id"
        loading={loading}
        dataSource={filtered}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'MST', dataIndex: 'company_id', key: 'company_id', width: 150 },
          { title: 'Tên doanh nghiệp', dataIndex: 'legal_name', key: 'legal_name' },
          { title: 'CSDL', dataIndex: 'database_name', key: 'database_name' },
          {
            title: 'Trạng thái',
            dataIndex: 'status',
            key: 'status',
            render: (status: ClientCompany['status']) => <StatusBadge status={status} />,
          },
          {
            title: 'Hành động',
            key: 'actions',
            render: (_, record) => (
              <Space>
                <Button type="link" onClick={() => onSelectDetail(record.company_id)}>
                  Chi tiết
                </Button>
                <Button
                  type="link"
                  disabled={record.status !== 'ACTIVE'}
                  onClick={() => onOpenWorkspace(record.company_id)}
                >
                  Mở Bàn làm việc
                </Button>
              </Space>
            ),
          },
        ]}
      />
    </Card>
  );
}
