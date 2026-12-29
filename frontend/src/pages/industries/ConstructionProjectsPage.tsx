import { Alert, Card, Table, Tag, Typography } from 'antd';
import { useQueries, useQuery } from '@tanstack/react-query';
import { industriesApi, type ConstructionProjectDto } from '../../api/client';
import { formatVnd, getErrorMessage } from '../reporting/format';

export function ConstructionProjectsPage() {
  const projectsQuery = useQuery({
    queryKey: ['construction-projects'],
    queryFn: () => industriesApi.listProjects(),
  });

  const projects = projectsQuery.data ?? [];
  const wipQueries = useQueries({
    queries: projects.map((p) => ({
      queryKey: ['construction-project-wip', p.id],
      queryFn: () => industriesApi.getProjectWipSummary(p.id),
      enabled: Boolean(p.id),
    })),
  });
  const wipById = new Map(
    wipQueries
      .filter((q) => q.data)
      .map((q) => [q.data!.project_id, q.data!]),
  );

  return (
    <Card title={<Typography.Title level={4} style={{ margin: 0 }}>Công trình & Hợp đồng Xây lắp</Typography.Title>}>
      {projectsQuery.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 12 }}
          message={`Không tải được danh sách công trình: ${getErrorMessage(projectsQuery.error)}`}
        />
      )}
      <Table<ConstructionProjectDto>
        rowKey="id"
        loading={projectsQuery.isLoading}
        dataSource={projects}
        locale={{ emptyText: 'Chưa có công trình xây lắp.' }}
        columns={[
          { title: 'Mã CT', dataIndex: 'code', width: 130 },
          { title: 'Tên công trình', dataIndex: 'name' },
          {
            title: 'Giá trị HĐ',
            dataIndex: 'contract_value',
            align: 'right',
            render: (v: string) => formatVnd(v),
          },
          {
            title: 'Chi phí dở dang (154)',
            key: 'actual_cost',
            align: 'right',
            render: (_, r) => {
              const wip = wipById.get(r.id);
              return wip ? formatVnd(wip.actual_cost) : '—';
            },
          },
          {
            title: 'Chênh lệch',
            key: 'variance',
            align: 'right',
            render: (_, r) => {
              const wip = wipById.get(r.id);
              return wip ? formatVnd(wip.variance) : '—';
            },
          },
          { title: 'Trạng thái', dataIndex: 'status', width: 140, render: (s: string) => <Tag color="blue">{s}</Tag> },
        ]}
      />
    </Card>
  );
}
