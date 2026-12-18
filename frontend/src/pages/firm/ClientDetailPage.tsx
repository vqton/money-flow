import { Button, Card, Descriptions, Space, Tabs, Typography } from 'antd';
import type { ClientCompany } from '../../api/client';
import { StatusBadge } from '../../components/StatusBadge';

export interface ClientDetailPageProps {
  client: ClientCompany | undefined;
  onBack: () => void;
  onOpenWorkspace: (companyId: string) => void;
}

export function ClientDetailPage({
  client,
  onBack,
  onOpenWorkspace,
}: ClientDetailPageProps) {
  if (!client) {
    return (
      <Card>
        <Typography.Text>Không tìm thấy thông tin khách hàng.</Typography.Text>
        <div style={{ marginTop: 12 }}>
          <Button onClick={onBack}>Quay lại danh sách</Button>
        </div>
      </Card>
    );
  }

  return (
    <Card
      title={
        <Space>
          <Typography.Title level={4} style={{ margin: 0 }}>
            {client.legal_name}
          </Typography.Title>
          <StatusBadge status={client.status} />
        </Space>
      }
      extra={
        <Space>
          <Button onClick={onBack}>Quay lại</Button>
          <Button
            type="primary"
            disabled={client.status !== 'ACTIVE'}
            onClick={() => onOpenWorkspace(client.company_id)}
          >
            Mở Bàn làm việc
          </Button>
        </Space>
      }
    >
      <Tabs
        items={[
          {
            key: 'legal',
            label: 'Thông tin pháp lý',
            children: (
              <Descriptions bordered column={2}>
                <Descriptions.Item label="Mã số thuế (MST)">{client.company_id}</Descriptions.Item>
                <Descriptions.Item label="Tên doanh nghiệp">{client.legal_name}</Descriptions.Item>
                <Descriptions.Item label="Trạng thái">
                  <StatusBadge status={client.status} />
                </Descriptions.Item>
                <Descriptions.Item label="Chế độ kế toán">TT 99/2025/TT-BTC</Descriptions.Item>
              </Descriptions>
            ),
          },
          {
            key: 'db',
            label: 'CSDL & Kết nối',
            children: (
              <Descriptions bordered column={2}>
                <Descriptions.Item label="Tên CSDL PostgreSQL">{client.database_name}</Descriptions.Item>
                <Descriptions.Item label="Trạng thái kết nối">Sẵn sàng</Descriptions.Item>
              </Descriptions>
            ),
          },
        ]}
      />
    </Card>
  );
}
