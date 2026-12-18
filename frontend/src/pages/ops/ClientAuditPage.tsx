import { useState } from 'react';
import { Card, Input, Table, Typography } from 'antd';

export function ClientAuditPage() {
  const [search, setSearch] = useState('');

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Nhật ký Thao tác Khách hàng</Typography.Title>}>
      <Input.Search
        placeholder="Lọc theo người dùng hoặc hành động..."
        allowClear
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        style={{ width: 300, marginBottom: 16 }}
      />
      <Table
        rowKey="id"
        dataSource={[]}
        locale={{ emptyText: 'Chưa có nhật ký thao tác trong kỳ.' }}
        columns={[
          { title: 'Thời gian', dataIndex: 'time', width: 170 },
          { title: 'Người dùng', dataIndex: 'actor', width: 130 },
          { title: 'Hành động', dataIndex: 'action', width: 160 },
          { title: 'Chi tiết', dataIndex: 'detail' },
        ]}
      />
    </Card>
  );
}
