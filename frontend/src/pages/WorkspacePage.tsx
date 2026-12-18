import { useState } from 'react';
import { Card, Col, Row, Statistic, Typography, message } from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { authApi, firmApi, type AuthMe } from '../api/client';
import { AppShell, type RouteKey } from '../components/AppShell';
import type { AccountingPeriodOption } from '../components/PeriodSelector';
import { FirmDashboardPage } from './firm/FirmDashboardPage';
import { ClientListPage } from './firm/ClientListPage';
import { ClientDetailPage } from './firm/ClientDetailPage';
import { ClientOnboardingPage } from './firm/ClientOnboardingPage';
import { CompanySetupPage } from './setup/CompanySetupPage';
import { AccountingPeriodsPage } from './setup/AccountingPeriodsPage';
import { ChartOfAccountsPage } from './setup/ChartOfAccountsPage';
import { OpeningBalancesPage } from './setup/OpeningBalancesPage';

interface WorkspacePageProps {
  me: AuthMe;
  onLogout: () => void;
}

const BREADCRUMBS: Record<RouteKey, string[]> = {
  'FIRM-DASH-001': ['Văn phòng', 'Tổng quan'],
  'FIRM-CLI-001': ['Văn phòng', 'Danh sách Khách hàng'],
  'FIRM-CLI-002': ['Văn phòng', 'Chi tiết Khách hàng'],
  'FIRM-ONB-001': ['Văn phòng', 'Tiếp nhận Khách hàng mới'],
  'ACC-DASH-001': ['Khách hàng', 'Bàn làm việc'],
  'ACC-SET-001': ['Khách hàng', 'Thiết lập', 'Thông tin & Chế độ'],
  'ACC-SET-002': ['Khách hàng', 'Thiết lập', 'Kỳ kế toán'],
  'ACC-SET-003': ['Khách hàng', 'Thiết lập', 'Hệ thống Tài khoản'],
  'ACC-SET-004': ['Khách hàng', 'Thiết lập', 'Số dư Đầu kỳ'],
};

export function WorkspacePage({ me, onLogout }: WorkspacePageProps) {
  const queryClient = useQueryClient();
  const [route, setRoute] = useState<RouteKey>(
    me.active_company_id ? 'ACC-DASH-001' : 'FIRM-DASH-001',
  );
  const [selectedClientId, setSelectedClientId] = useState<string | null>(null);
  const [activePeriod, setActivePeriod] = useState('12/2026');
  const [periods, setPeriods] = useState<AccountingPeriodOption[]>([
    { period_code: '11/2026', is_closed: true },
    { period_code: '12/2026', is_closed: false },
  ]);

  const { data: clients = [], isLoading: clientsLoading } = useQuery({
    queryKey: ['firm', 'clients'],
    queryFn: firmApi.listClients,
  });

  const switchMutation = useMutation({
    mutationFn: firmApi.switchClient,
    onSuccess: async () => {
      queryClient.clear();
      await queryClient.invalidateQueries({ queryKey: ['auth', 'me'] });
      setRoute('ACC-DASH-001');
      void message.success('Đã chuyển khách hàng');
    },
    onError: (err: Error) => {
      void message.error(err.message);
    },
  });

  const handleLogout = async () => {
    await authApi.logout();
    queryClient.clear();
    onLogout();
  };

  const activeClient = clients.find((c) => c.company_id === me.active_company_id);
  const detailClient = clients.find((c) => c.company_id === selectedClientId);

  return (
    <AppShell
      me={me}
      clients={clients}
      clientsLoading={clientsLoading}
      activeRoute={route}
      activePeriod={activePeriod}
      periods={periods}
      breadcrumb={BREADCRUMBS[route]}
      onNavigate={setRoute}
      onSwitchClient={(id) => switchMutation.mutateAsync(id).then(() => undefined)}
      onChangePeriod={setActivePeriod}
      onLogout={() => void handleLogout()}
    >
      {route === 'FIRM-DASH-001' && (
        <FirmDashboardPage
          clients={clients}
          loading={clientsLoading}
          onNavigate={setRoute}
          onOpenClient={(id) => void switchMutation.mutate(id)}
        />
      )}
      {route === 'FIRM-CLI-001' && (
        <ClientListPage
          clients={clients}
          loading={clientsLoading}
          onCreateNew={() => setRoute('FIRM-ONB-001')}
          onSelectDetail={(id) => {
            setSelectedClientId(id);
            setRoute('FIRM-CLI-002');
          }}
          onOpenWorkspace={(id) => void switchMutation.mutate(id)}
        />
      )}
      {route === 'FIRM-CLI-002' && (
        <ClientDetailPage
          client={detailClient}
          onBack={() => setRoute('FIRM-CLI-001')}
          onOpenWorkspace={(id) => void switchMutation.mutate(id)}
        />
      )}
      {route === 'FIRM-ONB-001' && (
        <ClientOnboardingPage
          onCancel={() => setRoute('FIRM-CLI-001')}
          onComplete={() => setRoute('FIRM-CLI-001')}
        />
      )}
      {route === 'ACC-DASH-001' && (
        <div>
          <Typography.Title level={4} style={{ marginBottom: 16 }}>
            Bàn làm việc — {activeClient?.legal_name ?? 'Chưa chọn khách hàng'}
          </Typography.Title>
          <Row gutter={16}>
            <Col span={6}>
              <Card><Statistic title="Tiền mặt & Ngân hàng" value={0} suffix="đ" /></Card>
            </Col>
            <Col span={6}>
              <Card><Statistic title="Phải thu (131)" value={0} suffix="đ" /></Card>
            </Col>
            <Col span={6}>
              <Card><Statistic title="Phải trả (331)" value={0} suffix="đ" /></Card>
            </Col>
            <Col span={6}>
              <Card><Statistic title="Tồn kho (156)" value={0} suffix="đ" /></Card>
            </Col>
          </Row>
        </div>
      )}
      {route === 'ACC-SET-001' && (
        <CompanySetupPage
          key={activeClient?.company_id ?? 'none'}
          companyId={activeClient?.company_id ?? ''}
          legalName={activeClient?.legal_name ?? ''}
        />
      )}
      {route === 'ACC-SET-002' && (
        <AccountingPeriodsPage
          periods={periods}
          onTogglePeriod={(code) =>
            setPeriods((prev) =>
              prev.map((p) => (p.period_code === code ? { ...p, is_closed: !p.is_closed } : p)),
            )
          }
        />
      )}
      {route === 'ACC-SET-003' && <ChartOfAccountsPage />}
      {route === 'ACC-SET-004' && <OpeningBalancesPage />}
    </AppShell>
  );
}
