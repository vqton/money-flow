import { Button, Card, Col, Row, Statistic, Table, Typography } from 'antd';
import { UserAddOutlined } from '@ant-design/icons';
import type { ClientCompany } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';
import type { RouteKey } from '../../components/AppShell';

export interface FirmDashboardPageProps {
  clients: ClientCompany[];
  loading?: boolean;
  onNavigate: (route: RouteKey) => void;
  onOpenClient: (companyId: string) => void;
}

export function FirmDashboardPage({
  clients,
  loading,
  onNavigate,
  onOpenClient,
}: FirmDashboardPageProps) {
  const activeCount = clients.filter((c) => c.status === 'ACTIVE').length;
  const onboardingCount = clients.filter((c) => c.status === 'ONBOARDING').length;
  const suspendedCount = clients.filter((c) => c.status === 'SUSPENDED').length;

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 16 }}>
        <Typography.Title level={4} style={{ margin: 0 }}>
          Tổng quan Văn phòng Kế toán
        </Typography.Title>
        <Button
          type="primary"
          icon={<UserAddOutlined />}
          onClick={() => onNavigate('FIRM-ONB-001')}
        >
          Tiếp nhận Khách hàng mới
        </Button>
      </div>

      <Row gutter={16} style={{ marginBottom: 24 }}>
        <Col span={6}>
          <Card>
            <Statistic title="Tổng số khách hàng" value={clients.length} />
          </Card>
        </Col>
        <Col span={6}>
          <Card>
            <Statistic title="Đang hoạt động" value={activeCount} valueStyle={{ color: '#16a34a' }} />
          </Card>
        </Col>
        <Col span={6}>
          <Card>
            <Statistic title="Chờ hoàn tất" value={onboardingCount} valueStyle={{ color: '#2563eb' }} />
          </Card>
        </Col>
        <Col span={6}>
          <Card>
            <Statistic title="Tạm ngưng" value={suspendedCount} valueStyle={{ color: '#dc2626' }} />
          </Card>
        </Col>
      </Row>

      <Card title="Danh sách Khách hàng cần theo dõi">
        <Table
          rowKey="company_id"
          loading={loading}
          dataSource={clients}
          pagination={{ pageSize: 10 }}
          columns={[
            { title: 'Mã số thuế', dataIndex: 'company_id', key: 'company_id', width: 150 },
            { title: 'Tên doanh nghiệp', dataIndex: 'legal_name', key: 'legal_name' },
            { title: 'CSDL riêng', dataIndex: 'database_name', key: 'database_name' },
            {
              title: 'Trạng thái',
              dataIndex: 'status',
              key: 'status',
              render: (status: ClientCompany['status']) => <StatusBadge status={status} />,
            },
            {
              title: 'Hành động',
              key: 'action',
              render: (_, record) => (
                <Button
                  type="link"
                  disabled={record.status !== 'ACTIVE'}
                  onClick={() => onOpenClient(record.company_id)}
                >
                  Mở Bàn làm việc
                </Button>
              ),
            },
          ]}
        />
      </Card>
    </div>
  );
}
