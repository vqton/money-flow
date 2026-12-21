import { useState } from 'react';
import { Alert, Card, Input, Table, Typography } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { setupApi } from '../../api/client';

export function ChartOfAccountsPage() {
  const [search, setSearch] = useState('');
  const { data: accounts = [], isLoading, isError, error } = useQuery({
    queryKey: ['accounting', 'accounts'],
    queryFn: setupApi.listAccounts,
    retry: false,
  });

  const filtered = accounts.filter(
    (a) =>
      a.account_code.includes(search.trim()) ||
      a.name_vi.toLowerCase().includes(search.trim().toLowerCase()),
  );

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Hệ thống Tài khoản</Typography.Title>}>
      {isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 16 }}
          message={`Không tải được hệ thống tài khoản: ${(error as Error).message}`}
        />
      )}
      <Input.Search
        placeholder="Tìm theo số tài khoản hoặc tên..."
        allowClear
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        style={{ width: 320, marginBottom: 16 }}
      />
      <Table
        rowKey="account_code"
        loading={isLoading}
        dataSource={filtered}
        pagination={false}
        columns={[
          { title: 'Số TK', dataIndex: 'account_code', key: 'account_code', width: 120 },
          { title: 'Tên tài khoản', dataIndex: 'name_vi', key: 'name_vi' },
          { title: 'Tính chất', dataIndex: 'normal_balance', key: 'normal_balance', width: 140 },
          {
            title: 'Trạng thái',
            dataIndex: 'is_active',
            key: 'is_active',
            width: 120,
            render: (active: boolean) => (active ? 'Đang dùng' : 'Ngưng'),
          },
        ]}
      />
    </Card>
  );
}
