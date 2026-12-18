import { useState } from 'react';
import { Card, Input, Table, Typography } from 'antd';

export function FirmAuditPage() {
  const [search, setSearch] = useState('');
  const rows = [
    { id: '1', time: '2026-12-18 08:00', actor: 'owner', action: 'LOGIN', target: 'accounting_control' },
  ].filter((r) => !search.trim() || r.actor.includes(search) || r.action.includes(search.toUpperCase()));

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Nhật ký Hệ thống Văn phòng</Typography.Title>}>
      <Input.Search
        placeholder="Lọc theo người dùng hoặc hành động..."
        allowClear
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        style={{ width: 300, marginBottom: 16 }}
      />
      <Table
        rowKey="id"
        dataSource={rows}
        pagination={{ pageSize: 20 }}
        columns={[
          { title: 'Thời gian', dataIndex: 'time', width: 170 },
          { title: 'Người dùng', dataIndex: 'actor', width: 130 },
          { title: 'Hành động', dataIndex: 'action', width: 150 },
          { title: 'Đối tượng', dataIndex: 'target' },
        ]}
      />
    </Card>
  );
}
