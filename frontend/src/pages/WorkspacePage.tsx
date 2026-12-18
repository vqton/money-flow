import { Button, Layout, Select, Space, Tag, Typography, message } from 'antd';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { AuthMe, authApi, firmApi } from '../api/client';

const { Header, Content } = Layout;

export function WorkspacePage({ me, onLogout }: { me: AuthMe; onLogout: () => void }) {
  const queryClient = useQueryClient();
  const { data: clients = [], isLoading } = useQuery({
    queryKey: ['firm', 'clients'],
    queryFn: firmApi.listClients,
  });

  const handleSwitch = async (companyId: string) => {
    try {
      await firmApi.switchClient(companyId);
      queryClient.clear();
      await queryClient.invalidateQueries({ queryKey: ['auth', 'me'] });
      message.success(`Đã chuyển sang MST ${companyId}`);
    } catch (e) {
      message.error(e instanceof Error ? e.message : 'Không thể chuyển công ty');
    }
  };

  const handleLogout = async () => {
    try {
      await authApi.logout();
    } finally {
      queryClient.clear();
      onLogout();
    }
  };

  return (
    <Layout style={{ minHeight: '100vh' }}>
      <Header style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', background: '#fff', borderBottom: '1px solid #e2e8f0' }}>
        <Space>
          <Typography.Text strong>Kế toán Dịch vụ</Typography.Text>
          <Select
            style={{ width: 280 }}
            placeholder="Chọn công ty khách hàng (MST)"
            loading={isLoading}
            value={me.active_company_id ?? undefined}
            onChange={handleSwitch}
            options={clients.map((c) => ({
              value: c.company_id,
              label: `${c.company_id} — ${c.legal_name}`,
            }))}
          />
          {me.active_company_id && <Tag color="blue">MST: {me.active_company_id}</Tag>}
        </Space>
        <Space>
          <Typography.Text>{me.full_name}</Typography.Text>
          <Button onClick={handleLogout}>Đăng xuất</Button>
        </Space>
      </Header>
      <Content style={{ padding: 24, background: '#f8fafc' }}>
        <Typography.Title level={4}>Không gian làm việc Kế toán</Typography.Title>
        <Typography.Paragraph type="secondary">
          {me.active_company_id
            ? `Đang làm việc trên dữ liệu độc lập của MST ${me.active_company_id}.`
            : 'Vui lòng chọn một công ty khách hàng ở thanh trên để bắt đầu.'}
        </Typography.Paragraph>
      </Content>
    </Layout>
  );
}
