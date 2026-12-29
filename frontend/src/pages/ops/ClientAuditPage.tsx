import { useState } from 'react';
import { Alert, Card, Input, Table, Tag, Typography } from 'antd';
import { useQuery } from '@tanstack/react-query';
import { opsApi, type AuditLogEntryDto } from '../../api/client';
import { getErrorMessage } from '../reporting/format';

export function ClientAuditPage() {
  const [search, setSearch] = useState('');

  const auditQuery = useQuery({
    queryKey: ['ops-audit-logs', search],
    queryFn: () => opsApi.listAuditLogs(search, 100),
  });

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Nhật ký Thao tác Khách hàng</Typography.Title>}>
      {auditQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 12 }}
          message={`Không tải được nhật ký thao tác: ${getErrorMessage(auditQuery.error)}`}
        />
      )}
      <Input.Search
        placeholder="Lọc theo người dùng, hành động hoặc chứng từ..."
        allowClear
        value={search}
        onChange={(e) => setSearch(e.target.value)}
        style={{ width: 320, marginBottom: 16 }}
      />
      <Table<AuditLogEntryDto>
        rowKey="id"
        loading={auditQuery.isLoading}
        dataSource={auditQuery.data ?? []}
        pagination={{ pageSize: 20, showSizeChanger: false }}
        locale={{ emptyText: 'Chưa có nhật ký thao tác trong kỳ.' }}
        columns={[
          {
            title: 'Thời gian',
            dataIndex: 'created_at',
            width: 185,
            render: (v: string) => v.replace('T', ' ').slice(0, 19),
          },
          { title: 'Người dùng', dataIndex: 'actor_username', width: 140 },
          {
            title: 'Hành động',
            dataIndex: 'action',
            width: 180,
            render: (v: string) => <Tag color="blue">{v}</Tag>,
          },
          {
            title: 'Đối tượng',
            key: 'entity',
            width: 160,
            render: (_, r) => `${r.entity_type} #${r.entity_id}`,
          },
          {
            title: 'Chi tiết',
            dataIndex: 'details',
            render: (d: Record<string, unknown> | null) => (d ? JSON.stringify(d) : '—'),
          },
        ]}
      />
    </Card>
  );
}
